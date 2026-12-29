/* Portable x87 hardware FPU C shim for DNA Calc — BloodCell Edition.
 *
 * Uses compiler-provided fixed-width integer typedef macros when available
 * (GCC/Clang) so `-U__x86_64__ -U_M_X64` syntax checks work even on x86_64
 * glibc hosts without 32-bit multilib headers, while falling back cleanly to
 * standard <stdint.h>/<stddef.h> on MSVC or any other ISO C compiler.
 */
#if defined(__UINT8_TYPE__) && defined(__UINT16_TYPE__) && defined(__UINT32_TYPE__) && \
    defined(__UINT64_TYPE__) && defined(__INT32_TYPE__) && defined(__SIZE_TYPE__)
typedef __UINT8_TYPE__  calc_u8;
typedef __UINT16_TYPE__ calc_u16;
typedef __UINT32_TYPE__ calc_u32;
typedef __UINT64_TYPE__ calc_u64;
typedef __INT32_TYPE__  calc_i32;
typedef __SIZE_TYPE__   calc_usize;
#else
#include <stdint.h>
#include <stddef.h>
typedef uint8_t  calc_u8;
typedef uint16_t calc_u16;
typedef uint32_t calc_u32;
typedef uint64_t calc_u64;
typedef int32_t  calc_i32;
typedef size_t   calc_usize;
#endif

typedef struct {
    calc_u8 bytes[10];
} CalcExt80;

#define CALC_X87_CW_CORE ((calc_u16)0x133Fu)
#define CALC_X87_CW_MASK_EXC ((calc_u16)0x003Fu)

#if (defined(__x86_64__) || defined(_M_X64)) && (defined(__GNUC__) || defined(__clang__))
#define CALC_X87_HW_ENABLED 1
#include <cpuid.h>
#else
#define CALC_X87_HW_ENABLED 0
#endif

#if !CALC_X87_HW_ENABLED
static void calc_ext80_zero(CalcExt80 *out) {
    if (out != (CalcExt80 *)0) {
        int i = 0;
        for (i = 0; i < 10; ++i) {
            out->bytes[i] = 0u;
        }
    }
}
#endif

/* Probes whether hardware x87 retains a 64-bit significand (CW = 0x037F):
 * 1.0 + 2^-60 requires 61 bits; on 64-bit x87 (1.0 + 2^-60) - 1.0 == 2^-60,
 * whereas Windows-on-ARM x64 emulation truncates x87 to 53 bits and yields 0.0.
 */
calc_i32 calc_x87_keeps_64_bits(void) {
#if CALC_X87_HW_ENABLED
    double one = 1.0;
    calc_u64 eps_bits = 0x3C30000000000000ULL;
    double eps = 0.0;
    __builtin_memcpy(&eps, &eps_bits, sizeof(eps));
    double diff = 0.0;
    calc_u16 cw_64 = (calc_u16)0x037Fu;
    calc_u16 cw_save = 0u;
    __asm__ __volatile__(
        "fnstcw %[save]\n\t"
        "fldcw %[cw]\n\t"
        "fldl %[one]\n\t"
        "faddl %[eps]\n\t"
        "fsubl %[one]\n\t"
        "fstpl %[diff]\n\t"
        "fnclex\n\t"
        "fldcw %[save]\n\t"
        : [diff] "=m"(diff), [save] "=&m"(cw_save)
        : [one] "m"(one), [eps] "m"(eps), [cw] "m"(cw_64)
    );
    calc_u64 diff_bits = 0u;
    __builtin_memcpy(&diff_bits, &diff, sizeof(diff_bits));
    return diff_bits == eps_bits ? 1 : 0;
#else
    return 0;
#endif
}

calc_i32 calc_x87_is_available(void) {
#if CALC_X87_HW_ENABLED
#ifdef _WIN32
    static volatile calc_i32 cached = 0;
    calc_i32 state = __atomic_load_n(&cached, __ATOMIC_RELAXED);
    if (state == 0) {
        state = calc_x87_keeps_64_bits() ? 1 : 2;
        __atomic_store_n(&cached, state, __ATOMIC_RELAXED);
    }
    return state == 1 ? 1 : 0;
#else
    return 1;
#endif
#else
    return 0;
#endif
}

calc_i32 calc_x87_cpuid_vendor(calc_u8 *out, calc_usize out_len) {
#if CALC_X87_HW_ENABLED
    if (out == (calc_u8 *)0 || out_len < 12u) {
        return 0;
    }
    unsigned int eax = 0u, ebx = 0u, ecx = 0u, edx = 0u;
    if (!__get_cpuid(0u, &eax, &ebx, &ecx, &edx)) {
        return 0;
    }
    calc_u32 b32 = (calc_u32)ebx;
    calc_u32 d32 = (calc_u32)edx;
    calc_u32 c32 = (calc_u32)ecx;
    __builtin_memcpy(out + 0u, &b32, 4u);
    __builtin_memcpy(out + 4u, &d32, 4u);
    __builtin_memcpy(out + 8u, &c32, 4u);
    return 12;
#else
    (void)out;
    (void)out_len;
    return 0;
#endif
}

calc_u16 calc_x87_read_cw(void) {
#if CALC_X87_HW_ENABLED
    calc_u16 cw = 0u;
    __asm__ __volatile__("fnstcw %0" : "=m"(cw));
    return cw;
#else
    return 0u;
#endif
}

calc_u16 calc_x87_read_sw(void) {
#if CALC_X87_HW_ENABLED
    calc_u16 sw = 0u;
    __asm__ __volatile__("fnstsw %0" : "=m"(sw));
    return sw;
#else
    return 0u;
#endif
}

void calc_x87_set_cw(calc_u16 cw) {
#if CALC_X87_HW_ENABLED
    __asm__ __volatile__("fldcw %0" : : "m"(cw));
#else
    (void)cw;
#endif
}

void calc_x87_clear_exceptions(void) {
#if CALC_X87_HW_ENABLED
    __asm__ __volatile__("fnclex");
#endif
}

double calc_x87_add_f64(double a, double b) {
#if CALC_X87_HW_ENABLED
    double result = 0.0;
    calc_u16 cw_core = CALC_X87_CW_CORE;
    calc_u16 cw_save = 0u;
    __asm__ __volatile__(
        "fnstcw %[save]\n\t"
        "fldcw %[core]\n\t"
        "fldl %[a]\n\t"
        "faddl %[b]\n\t"
        "fstpl %[res]\n\t"
        "fnclex\n\t"
        "fldcw %[save]\n\t"
        : [res] "=m"(result), [save] "=&m"(cw_save)
        : [a] "m"(a), [b] "m"(b), [core] "m"(cw_core)
    );
    return result;
#else
    (void)a;
    (void)b;
    return 0.0;
#endif
}

double calc_x87_sub_f64(double a, double b) {
#if CALC_X87_HW_ENABLED
    double result = 0.0;
    calc_u16 cw_core = CALC_X87_CW_CORE;
    calc_u16 cw_save = 0u;
    __asm__ __volatile__(
        "fnstcw %[save]\n\t"
        "fldcw %[core]\n\t"
        "fldl %[a]\n\t"
        "fsubl %[b]\n\t"
        "fstpl %[res]\n\t"
        "fnclex\n\t"
        "fldcw %[save]\n\t"
        : [res] "=m"(result), [save] "=&m"(cw_save)
        : [a] "m"(a), [b] "m"(b), [core] "m"(cw_core)
    );
    return result;
#else
    (void)a;
    (void)b;
    return 0.0;
#endif
}

double calc_x87_mul_f64(double a, double b) {
#if CALC_X87_HW_ENABLED
    double result = 0.0;
    calc_u16 cw_core = CALC_X87_CW_CORE;
    calc_u16 cw_save = 0u;
    __asm__ __volatile__(
        "fnstcw %[save]\n\t"
        "fldcw %[core]\n\t"
        "fldl %[a]\n\t"
        "fldl %[b]\n\t"
        "fmulp %%st, %%st(1)\n\t"
        "fstpl %[res]\n\t"
        "fnclex\n\t"
        "fldcw %[save]\n\t"
        : [res] "=m"(result), [save] "=&m"(cw_save)
        : [a] "m"(a), [b] "m"(b), [core] "m"(cw_core)
    );
    return result;
#else
    (void)a;
    (void)b;
    return 0.0;
#endif
}

double calc_x87_div_f64(double a, double b) {
#if CALC_X87_HW_ENABLED
    double result = 0.0;
    calc_u16 cw_core = CALC_X87_CW_CORE;
    calc_u16 cw_save = 0u;
    __asm__ __volatile__(
        "fnstcw %[save]\n\t"
        "fldcw %[core]\n\t"
        "fldl %[a]\n\t"
        "fdivl %[b]\n\t"
        "fstpl %[res]\n\t"
        "fnclex\n\t"
        "fldcw %[save]\n\t"
        : [res] "=m"(result), [save] "=&m"(cw_save)
        : [a] "m"(a), [b] "m"(b), [core] "m"(cw_core)
    );
    return result;
#else
    (void)a;
    (void)b;
    return 0.0;
#endif
}

double calc_x87_recip_f64(double x) {
#if CALC_X87_HW_ENABLED
    double result = 0.0;
    calc_u16 cw_core = CALC_X87_CW_CORE;
    calc_u16 cw_save = 0u;
    __asm__ __volatile__(
        "fnstcw %[save]\n\t"
        "fldcw %[core]\n\t"
        "fld1\n\t"
        "fdivl %[x]\n\t"
        "fstpl %[res]\n\t"
        "fnclex\n\t"
        "fldcw %[save]\n\t"
        : [res] "=m"(result), [save] "=&m"(cw_save)
        : [x] "m"(x), [core] "m"(cw_core)
    );
    return result;
#else
    (void)x;
    return 0.0;
#endif
}

double calc_x87_sqrt_f64(double x) {
#if CALC_X87_HW_ENABLED
    double result = 0.0;
    calc_u16 cw_core = CALC_X87_CW_CORE;
    calc_u16 cw_save = 0u;
    __asm__ __volatile__(
        "fnstcw %[save]\n\t"
        "fldcw %[core]\n\t"
        "fldl %[x]\n\t"
        "fsqrt\n\t"
        "fstpl %[res]\n\t"
        "fnclex\n\t"
        "fldcw %[save]\n\t"
        : [res] "=m"(result), [save] "=&m"(cw_save)
        : [x] "m"(x), [core] "m"(cw_core)
    );
    return result;
#else
    (void)x;
    return 0.0;
#endif
}

double calc_x87_atan_f64(double x) {
#if CALC_X87_HW_ENABLED
    double result = 0.0;
    calc_u16 cw_core = CALC_X87_CW_CORE;
    calc_u16 cw_save = 0u;
    __asm__ __volatile__(
        "fnstcw %[save]\n\t"
        "fldcw %[core]\n\t"
        "fldl %[x]\n\t"
        "fld1\n\t"
        "fpatan\n\t"
        "fstpl %[res]\n\t"
        "fnclex\n\t"
        "fldcw %[save]\n\t"
        : [res] "=m"(result), [save] "=&m"(cw_save)
        : [x] "m"(x), [core] "m"(cw_core)
    );
    return result;
#else
    (void)x;
    return 0.0;
#endif
}

double calc_x87_atan_reduced_f64(double x) {
#if CALC_X87_HW_ENABLED
    calc_u64 x_bits = 0u;
    __builtin_memcpy(&x_bits, &x, sizeof(x_bits));
    calc_u64 mag_bits = x_bits & 0x7FFFFFFFFFFFFFFFULL;
    double magnitude = 0.0;
    __builtin_memcpy(&magnitude, &mag_bits, sizeof(magnitude));
    if (magnitude <= 1.0) {
        return calc_x87_atan_f64(x);
    }
    double result = 0.0;
    double two = 2.0;
    calc_u16 cw_core = CALC_X87_CW_CORE;
    calc_u16 cw_save = 0u;
    /* In AT&T syntax, `fsubp %st, %st(1)` encodes opcode DE E1: st(1) = st(0) - st(1), pop
     * (= pi/2 - atan(1/|x|), matching Intel `fsubrp st(1), st(0)`). */
    __asm__ __volatile__(
        "fnstcw %[save]\n\t"
        "fldcw %[core]\n\t"
        "fld1\n\t"
        "fldl %[x]\n\t"
        "fpatan\n\t"
        "fldpi\n\t"
        "fdivl %[two]\n\t"
        "fsubp %%st, %%st(1)\n\t"
        "fstpl %[res]\n\t"
        "fnclex\n\t"
        "fldcw %[save]\n\t"
        : [res] "=m"(result), [save] "=&m"(cw_save)
        : [x] "m"(magnitude), [two] "m"(two), [core] "m"(cw_core)
    );
    calc_u64 res_bits = 0u;
    __builtin_memcpy(&res_bits, &result, sizeof(res_bits));
    res_bits = (res_bits & 0x7FFFFFFFFFFFFFFFULL) | (x_bits & 0x8000000000000000ULL);
    __builtin_memcpy(&result, &res_bits, sizeof(result));
    return result;
#else
    (void)x;
    return 0.0;
#endif
}

void calc_x87_ext_from_f64(double x, CalcExt80 *out) {
#if CALC_X87_HW_ENABLED
    calc_u16 cw_core = CALC_X87_CW_CORE;
    calc_u16 cw_save = 0u;
    __asm__ __volatile__(
        "fnstcw %[save]\n\t"
        "fldcw %[core]\n\t"
        "fldl %[x]\n\t"
        "fstpt %[out]\n\t"
        "fnclex\n\t"
        "fldcw %[save]\n\t"
        : [out] "=m"(*out), [save] "=&m"(cw_save)
        : [x] "m"(x), [core] "m"(cw_core)
    );
#else
    (void)x;
    calc_ext80_zero(out);
#endif
}

double calc_x87_ext_to_f64(const CalcExt80 *x, calc_u16 cw) {
#if CALC_X87_HW_ENABLED
    double result = 0.0;
    calc_u16 masked_cw = (calc_u16)(cw | CALC_X87_CW_MASK_EXC);
    calc_u16 cw_save = 0u;
    __asm__ __volatile__(
        "fnstcw %[save]\n\t"
        "fldcw %[cw]\n\t"
        "fldt %[x]\n\t"
        "fstpl %[res]\n\t"
        "fnclex\n\t"
        "fldcw %[save]\n\t"
        : [res] "=m"(result), [save] "=&m"(cw_save)
        : [x] "m"(*x), [cw] "m"(masked_cw)
    );
    return result;
#else
    (void)x;
    (void)cw;
    return 0.0;
#endif
}

void calc_x87_ext_add(const CalcExt80 *a, const CalcExt80 *b, calc_u16 cw, CalcExt80 *out) {
#if CALC_X87_HW_ENABLED
    calc_u16 masked_cw = (calc_u16)(cw | CALC_X87_CW_MASK_EXC);
    calc_u16 cw_save = 0u;
    __asm__ __volatile__(
        "fnstcw %[save]\n\t"
        "fldcw %[cw]\n\t"
        "fldt %[a]\n\t"
        "fldt %[b]\n\t"
        "faddp %%st, %%st(1)\n\t"
        "fstpt %[out]\n\t"
        "fnclex\n\t"
        "fldcw %[save]\n\t"
        : [out] "=m"(*out), [save] "=&m"(cw_save)
        : [a] "m"(*a), [b] "m"(*b), [cw] "m"(masked_cw)
    );
#else
    (void)a;
    (void)b;
    (void)cw;
    calc_ext80_zero(out);
#endif
}

void calc_x87_ext_sub(const CalcExt80 *a, const CalcExt80 *b, calc_u16 cw, CalcExt80 *out) {
#if CALC_X87_HW_ENABLED
    calc_u16 masked_cw = (calc_u16)(cw | CALC_X87_CW_MASK_EXC);
    calc_u16 cw_save = 0u;
    /* In AT&T syntax, `fsubrp %st, %st(1)` encodes opcode DE E9: st(1) = st(1) - st(0) = a - b, pop. */
    __asm__ __volatile__(
        "fnstcw %[save]\n\t"
        "fldcw %[cw]\n\t"
        "fldt %[a]\n\t"
        "fldt %[b]\n\t"
        "fsubrp %%st, %%st(1)\n\t"
        "fstpt %[out]\n\t"
        "fnclex\n\t"
        "fldcw %[save]\n\t"
        : [out] "=m"(*out), [save] "=&m"(cw_save)
        : [a] "m"(*a), [b] "m"(*b), [cw] "m"(masked_cw)
    );
#else
    (void)a;
    (void)b;
    (void)cw;
    calc_ext80_zero(out);
#endif
}

void calc_x87_ext_mul(const CalcExt80 *a, const CalcExt80 *b, calc_u16 cw, CalcExt80 *out) {
#if CALC_X87_HW_ENABLED
    calc_u16 masked_cw = (calc_u16)(cw | CALC_X87_CW_MASK_EXC);
    calc_u16 cw_save = 0u;
    __asm__ __volatile__(
        "fnstcw %[save]\n\t"
        "fldcw %[cw]\n\t"
        "fldt %[a]\n\t"
        "fldt %[b]\n\t"
        "fmulp %%st, %%st(1)\n\t"
        "fstpt %[out]\n\t"
        "fnclex\n\t"
        "fldcw %[save]\n\t"
        : [out] "=m"(*out), [save] "=&m"(cw_save)
        : [a] "m"(*a), [b] "m"(*b), [cw] "m"(masked_cw)
    );
#else
    (void)a;
    (void)b;
    (void)cw;
    calc_ext80_zero(out);
#endif
}

void calc_x87_ext_div(const CalcExt80 *a, const CalcExt80 *b, calc_u16 cw, CalcExt80 *out) {
#if CALC_X87_HW_ENABLED
    calc_u16 masked_cw = (calc_u16)(cw | CALC_X87_CW_MASK_EXC);
    calc_u16 cw_save = 0u;
    /* In AT&T syntax, `fdivrp %st, %st(1)` encodes opcode DE F9: st(1) = st(1) / st(0) = a / b, pop. */
    __asm__ __volatile__(
        "fnstcw %[save]\n\t"
        "fldcw %[cw]\n\t"
        "fldt %[a]\n\t"
        "fldt %[b]\n\t"
        "fdivrp %%st, %%st(1)\n\t"
        "fstpt %[out]\n\t"
        "fnclex\n\t"
        "fldcw %[save]\n\t"
        : [out] "=m"(*out), [save] "=&m"(cw_save)
        : [a] "m"(*a), [b] "m"(*b), [cw] "m"(masked_cw)
    );
#else
    (void)a;
    (void)b;
    (void)cw;
    calc_ext80_zero(out);
#endif
}

void calc_x87_ext_sqrt(const CalcExt80 *x, calc_u16 cw, CalcExt80 *out) {
#if CALC_X87_HW_ENABLED
    calc_u16 masked_cw = (calc_u16)(cw | CALC_X87_CW_MASK_EXC);
    calc_u16 cw_save = 0u;
    __asm__ __volatile__(
        "fnstcw %[save]\n\t"
        "fldcw %[cw]\n\t"
        "fldt %[x]\n\t"
        "fsqrt\n\t"
        "fstpt %[out]\n\t"
        "fnclex\n\t"
        "fldcw %[save]\n\t"
        : [out] "=m"(*out), [save] "=&m"(cw_save)
        : [x] "m"(*x), [cw] "m"(masked_cw)
    );
#else
    (void)x;
    (void)cw;
    calc_ext80_zero(out);
#endif
}

void calc_x87_ext_rndint(const CalcExt80 *x, calc_u16 cw, CalcExt80 *out) {
#if CALC_X87_HW_ENABLED
    calc_u16 masked_cw = (calc_u16)(cw | CALC_X87_CW_MASK_EXC);
    calc_u16 cw_save = 0u;
    __asm__ __volatile__(
        "fnstcw %[save]\n\t"
        "fldcw %[cw]\n\t"
        "fldt %[x]\n\t"
        "frndint\n\t"
        "fstpt %[out]\n\t"
        "fnclex\n\t"
        "fldcw %[save]\n\t"
        : [out] "=m"(*out), [save] "=&m"(cw_save)
        : [x] "m"(*x), [cw] "m"(masked_cw)
    );
#else
    (void)x;
    (void)cw;
    calc_ext80_zero(out);
#endif
}

void calc_x87_ext_scale(const CalcExt80 *x, const CalcExt80 *k, calc_u16 cw, CalcExt80 *out) {
#if CALC_X87_HW_ENABLED
    calc_u16 masked_cw = (calc_u16)(cw | CALC_X87_CW_MASK_EXC);
    calc_u16 cw_save = 0u;
    __asm__ __volatile__(
        "fnstcw %[save]\n\t"
        "fldcw %[cw]\n\t"
        "fldt %[k]\n\t"
        "fldt %[x]\n\t"
        "fscale\n\t"
        "fstpt %[out]\n\t"
        "fstp %%st(0)\n\t"
        "fnclex\n\t"
        "fldcw %[save]\n\t"
        : [out] "=m"(*out), [save] "=&m"(cw_save)
        : [x] "m"(*x), [k] "m"(*k), [cw] "m"(masked_cw)
    );
#else
    (void)x;
    (void)k;
    (void)cw;
    calc_ext80_zero(out);
#endif
}

calc_u8 calc_x87_ext_prem1_quo(const CalcExt80 *x, const CalcExt80 *m, calc_u16 cw, CalcExt80 *out) {
#if CALC_X87_HW_ENABLED
    calc_u16 masked_cw = (calc_u16)(cw | CALC_X87_CW_MASK_EXC);
    calc_u16 cw_save = 0u;
    calc_u16 status = 0u;
    __asm__ __volatile__(
        "fnstcw %[save]\n\t"
        "fldcw %[cw]\n\t"
        "fldt %[m]\n\t"
        "fldt %[x]\n\t"
        "1:\n\t"
        "fprem1\n\t"
        "fnstsw %[status]\n\t"
        "testb $4, %%ah\n\t"
        "jnz 1b\n\t"
        "fstpt %[out]\n\t"
        "fstp %%st(0)\n\t"
        "fnclex\n\t"
        "fldcw %[save]\n\t"
        : [out] "=m"(*out), [save] "=&m"(cw_save), [status] "=&a"(status)
        : [x] "m"(*x), [m] "m"(*m), [cw] "m"(masked_cw)
        : "cc"
    );
    calc_u8 q0 = (calc_u8)((status >> 9u) & 1u);
    calc_u8 q1 = (calc_u8)((status >> 14u) & 1u);
    calc_u8 q2 = (calc_u8)((status >> 8u) & 1u);
    return (calc_u8)(q0 | (calc_u8)(q1 << 1u) | (calc_u8)(q2 << 2u));
#else
    (void)x;
    (void)m;
    (void)cw;
    calc_ext80_zero(out);
    return 0u;
#endif
}

void calc_x87_ext_f2xm1(const CalcExt80 *x, calc_u16 cw, CalcExt80 *out) {
#if CALC_X87_HW_ENABLED
    calc_u16 masked_cw = (calc_u16)(cw | CALC_X87_CW_MASK_EXC);
    calc_u16 cw_save = 0u;
    __asm__ __volatile__(
        "fnstcw %[save]\n\t"
        "fldcw %[cw]\n\t"
        "fldt %[x]\n\t"
        "f2xm1\n\t"
        "fstpt %[out]\n\t"
        "fnclex\n\t"
        "fldcw %[save]\n\t"
        : [out] "=m"(*out), [save] "=&m"(cw_save)
        : [x] "m"(*x), [cw] "m"(masked_cw)
    );
#else
    (void)x;
    (void)cw;
    calc_ext80_zero(out);
#endif
}

void calc_x87_ext_fyl2x(const CalcExt80 *y, const CalcExt80 *x, calc_u16 cw, CalcExt80 *out) {
#if CALC_X87_HW_ENABLED
    calc_u16 masked_cw = (calc_u16)(cw | CALC_X87_CW_MASK_EXC);
    calc_u16 cw_save = 0u;
    __asm__ __volatile__(
        "fnstcw %[save]\n\t"
        "fldcw %[cw]\n\t"
        "fldt %[y]\n\t"
        "fldt %[x]\n\t"
        "fyl2x\n\t"
        "fstpt %[out]\n\t"
        "fnclex\n\t"
        "fldcw %[save]\n\t"
        : [out] "=m"(*out), [save] "=&m"(cw_save)
        : [y] "m"(*y), [x] "m"(*x), [cw] "m"(masked_cw)
    );
#else
    (void)y;
    (void)x;
    (void)cw;
    calc_ext80_zero(out);
#endif
}

void calc_x87_ext_fpatan(const CalcExt80 *y, const CalcExt80 *x, calc_u16 cw, CalcExt80 *out) {
#if CALC_X87_HW_ENABLED
    calc_u16 masked_cw = (calc_u16)(cw | CALC_X87_CW_MASK_EXC);
    calc_u16 cw_save = 0u;
    __asm__ __volatile__(
        "fnstcw %[save]\n\t"
        "fldcw %[cw]\n\t"
        "fldt %[y]\n\t"
        "fldt %[x]\n\t"
        "fpatan\n\t"
        "fstpt %[out]\n\t"
        "fnclex\n\t"
        "fldcw %[save]\n\t"
        : [out] "=m"(*out), [save] "=&m"(cw_save)
        : [y] "m"(*y), [x] "m"(*x), [cw] "m"(masked_cw)
    );
#else
    (void)y;
    (void)x;
    (void)cw;
    calc_ext80_zero(out);
#endif
}

void calc_x87_ext_tan(const CalcExt80 *x, calc_u16 cw, CalcExt80 *out) {
#if CALC_X87_HW_ENABLED
    calc_u16 masked_cw = (calc_u16)(cw | CALC_X87_CW_MASK_EXC);
    calc_u16 cw_save = 0u;
    calc_u16 status = 0u;
    __asm__ __volatile__(
        "fnstcw %[save]\n\t"
        "fldcw %[cw]\n\t"
        "fldt %[x]\n\t"
        "fptan\n\t"
        "fnstsw %[status]\n\t"
        "testb $4, %%ah\n\t"
        "jnz 1f\n\t"
        "fstp %%st(0)\n\t"
        "1:\n\t"
        "fstpt %[out]\n\t"
        "fnclex\n\t"
        "fldcw %[save]\n\t"
        : [out] "=m"(*out), [save] "=&m"(cw_save), [status] "=&a"(status)
        : [x] "m"(*x), [cw] "m"(masked_cw)
        : "cc"
    );
#else
    (void)x;
    (void)cw;
    calc_ext80_zero(out);
#endif
}
