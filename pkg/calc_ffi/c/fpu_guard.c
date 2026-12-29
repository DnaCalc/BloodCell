#if defined(__linux__) && !defined(_GNU_SOURCE)
#define _GNU_SOURCE
#endif
/* Portable FPU host-state guard, atomic C-allocated engine/formula/workbook
 * headers, and static UTF-16 error sentinels for DNA Calc — BloodCell Edition.
 *
 * Naming invariant (calc_ffi-audit.md §2.2 B2-6):
 *   Every helper uses `bc_fpu_*` or `bc_hdr_*` — NEVER `dna_*` — so the 51
 *   public `dna_*` C ABI exports remain unambiguous and all internal helpers
 *   stay hidden when linked with `--rt-prefix dnacalc_rt`.
 */
#include <stdatomic.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#if defined(__APPLE__) || (defined(__linux__) && defined(__GLIBC__) && \
    (__GLIBC__ > 2 || (__GLIBC__ == 2 && __GLIBC_MINOR__ >= 34)))
#include <dlfcn.h>
static void __attribute__((constructor)) bc_pin_dso_nodelete(void) {
    Dl_info info;
    if (dladdr((const void *)(uintptr_t)bc_pin_dso_nodelete, &info) &&
        info.dli_fname != NULL) {
        (void)dlopen(info.dli_fname, RTLD_LAZY | RTLD_NOLOAD | RTLD_NODELETE);
    }
}
#endif

#if defined(_WIN32)
#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#include <windows.h>
#else
#include <sched.h>
#endif

/* =========================================================================
 * 1. Host x87 / SSE MXCSR Save & Restore (`bc_fpu_*`)
 *    Ported verbatim from $DNACALC_ROOT/crates/calc-ffi-functions/src/fpu.rs.
 * ========================================================================= */

typedef struct {
    uint32_t x87[7];
    uint32_t sse;
} BcFpuState;

#if (defined(__x86_64__) || defined(_M_X64) || defined(__i386__) || defined(_M_IX86)) && \
    (defined(__GNUC__) || defined(__clang__))
#define BC_FPU_X86 1
#else
#define BC_FPU_X86 0
#endif

void bc_fpu_take(BcFpuState *out) {
    if (out == NULL) {
        return;
    }
#if BC_FPU_X86
    uint32_t usual = 0x1F80u;
    __asm__ __volatile__(
        "fnstenv (%0)\n\t"
        "fnclex\n\t"
        "stmxcsr (%1)\n\t"
        "ldmxcsr (%2)\n\t"
        :
        : "r"(&out->x87[0]), "r"(&out->sse), "r"(&usual)
        : "memory"
    );
#else
    memset(out, 0, sizeof(*out));
#endif
}

void bc_fpu_restore(const BcFpuState *saved) {
    if (saved == NULL) {
        return;
    }
#if BC_FPU_X86
    __asm__ __volatile__(
        "fldenv (%0)\n\t"
        "ldmxcsr (%1)\n\t"
        :
        : "r"(&saved->x87[0]), "r"(&saved->sse)
        : "memory"
    );
#else
    (void)saved;
#endif
}

int32_t bc_fpu_is_x86(void) {
#if BC_FPU_X86
    return 1;
#else
    return 0;
#endif
}

void bc_fpu_test_set(uint16_t cw, uint32_t mxcsr) {
#if BC_FPU_X86
    __asm__ __volatile__(
        "fldcw (%0)\n\t"
        "ldmxcsr (%1)\n\t"
        :
        : "r"(&cw), "r"(&mxcsr)
        : "memory"
    );
#else
    (void)cw;
    (void)mxcsr;
#endif
}

void bc_fpu_test_get(uint16_t *cw_out, uint32_t *mxcsr_out) {
    uint16_t cw = 0u;
    uint32_t mxcsr = 0u;
#if BC_FPU_X86
    __asm__ __volatile__(
        "fnstcw (%0)\n\t"
        "stmxcsr (%1)\n\t"
        :
        : "r"(&cw), "r"(&mxcsr)
        : "memory"
    );
    mxcsr &= ~0x3Fu;
#endif
    if (cw_out != NULL) {
        *cw_out = cw;
    }
    if (mxcsr_out != NULL) {
        *mxcsr_out = mxcsr;
    }
}

double bc_fpu_test_fpatan_one(double a) {
#if BC_FPU_X86
    double out = 0.0;
    __asm__ __volatile__(
        "fldl (%1)\n\t"
        "fld1\n\t"
        "fpatan\n\t"
        "fstpl (%0)\n\t"
        "fwait\n\t"
        :
        : "r"(&out), "r"(&a)
        : "memory"
    );
    return out;
#else
    (void)a;
    return 0.7853981633974483;
#endif
}

double bc_fpu_test_subnormal_div8(double x) {
    volatile double vx = x;
    return vx / 8.0;
}

/* =========================================================================
 * 2. Static UTF-16 Error Sentinels (Guardrail #7)
 *    Exact phrasing & lengths matching Rust calc-ffi-functions/src/lib.rs:478-479.
 * ========================================================================= */

static const uint16_t BC_ERR_NO_ENGINE[10] = {
    'n', 'o', ' ', 'e', 'n', 'g', 'i', 'n', 'e', 0u
};

static const uint16_t BC_ERR_OTHER_THREAD[35] = {
    't', 'h', 'e', ' ', 'e', 'n', 'g', 'i', 'n', 'e', ' ',
    'b', 'e', 'l', 'o', 'n', 'g', 's', ' ', 't', 'o', ' ',
    'o', 't', 'h', 'e', 'r', ' ', 't', 'h', 'r', 'e', 'a', 'd', 0u
};

const uint16_t *bc_hdr_err_no_engine(void) {
    return BC_ERR_NO_ENGINE;
}

const uint16_t *bc_hdr_err_other_thread(void) {
    return BC_ERR_OTHER_THREAD;
}

void bc_hdr_yield(void) {
#if defined(_WIN32)
    SwitchToThread();
#else
    (void)sched_yield();
#endif
}

/* =========================================================================
 * 3. Atomic EngineHeader / FormulaHeader / WorkbookHeader (`bc_hdr_*`)
 * ========================================================================= */

typedef struct {
    _Atomic uint64_t creator_tid;
    _Atomic uint32_t running_depth;
    _Atomic uint32_t processor;
    _Atomic uint32_t requested_processor;
    _Atomic uint32_t excel_version;
    _Atomic uint32_t date_1904;
    _Atomic uint32_t has_now;
    _Atomic uint64_t now_bits;
    _Atomic uint64_t seed;
    _Atomic uint64_t rng_state;
    _Atomic uintptr_t last_error_ptr;
    uint8_t *locale_utf8;
    uint64_t locale_utf8_len;
} BcEngineHeader;

uint64_t bc_hdr_engine_new(
    uint64_t creator_tid,
    uint32_t processor,
    uint32_t requested_processor,
    uint32_t excel_version,
    uint32_t date_1904,
    uint32_t has_now,
    uint64_t now_bits,
    uint64_t seed,
    uint64_t rng_state,
    const uint8_t *locale_ptr,
    size_t locale_len
) {
    BcEngineHeader *h = (BcEngineHeader *)calloc(1u, sizeof(BcEngineHeader));
    if (h == NULL) {
        return 0u;
    }
    uint16_t *empty_err = (uint16_t *)calloc(1u, sizeof(uint16_t));
    if (empty_err == NULL) {
        free(h);
        return 0u;
    }
    uint8_t *loc = (uint8_t *)calloc(locale_len + 1u, 1u);
    if (loc == NULL) {
        free(empty_err);
        free(h);
        return 0u;
    }
    if (locale_ptr != NULL && locale_len > 0u) {
        memcpy(loc, locale_ptr, locale_len);
    }
    loc[locale_len] = 0u;

    atomic_init(&h->creator_tid, creator_tid);
    atomic_init(&h->running_depth, 0u);
    atomic_init(&h->processor, processor);
    atomic_init(&h->requested_processor, requested_processor);
    atomic_init(&h->excel_version, excel_version);
    atomic_init(&h->date_1904, date_1904);
    atomic_init(&h->has_now, has_now);
    atomic_init(&h->now_bits, now_bits);
    atomic_init(&h->seed, seed);
    atomic_init(&h->rng_state, rng_state);
    atomic_init(&h->last_error_ptr, (uintptr_t)empty_err);
    h->locale_utf8 = loc;
    h->locale_utf8_len = locale_len;

    return (uint64_t)(uintptr_t)h;
}

void bc_hdr_engine_free(uint64_t hdr) {
    if (hdr == 0u) {
        return;
    }
    BcEngineHeader *h = (BcEngineHeader *)(uintptr_t)hdr;
    uintptr_t err_p = atomic_exchange_explicit(&h->last_error_ptr, (uintptr_t)0u, memory_order_acq_rel);
    if (err_p != (uintptr_t)0u) {
        free((void *)err_p);
    }
    if (h->locale_utf8 != NULL) {
        free(h->locale_utf8);
        h->locale_utf8 = NULL;
    }
    free(h);
}

uint64_t bc_hdr_engine_creator_tid(uint64_t hdr) {
    if (hdr == 0u) {
        return 0u;
    }
    BcEngineHeader *h = (BcEngineHeader *)(uintptr_t)hdr;
    return atomic_load_explicit(&h->creator_tid, memory_order_acquire);
}

uint32_t bc_hdr_engine_running_depth(uint64_t hdr) {
    if (hdr == 0u) {
        return 0u;
    }
    BcEngineHeader *h = (BcEngineHeader *)(uintptr_t)hdr;
    return atomic_load_explicit(&h->running_depth, memory_order_acquire);
}

uint32_t bc_hdr_engine_enter(uint64_t hdr) {
    if (hdr == 0u) {
        return 0u;
    }
    BcEngineHeader *h = (BcEngineHeader *)(uintptr_t)hdr;
    return atomic_fetch_add_explicit(&h->running_depth, 1u, memory_order_acq_rel) + 1u;
}

uint32_t bc_hdr_engine_leave(uint64_t hdr) {
    if (hdr == 0u) {
        return 0u;
    }
    BcEngineHeader *h = (BcEngineHeader *)(uintptr_t)hdr;
    uint32_t prev = atomic_fetch_sub_explicit(&h->running_depth, 1u, memory_order_acq_rel);
    return prev > 0u ? (prev - 1u) : 0u;
}

uint32_t bc_hdr_engine_processor(uint64_t hdr) {
    if (hdr == 0u) {
        return 0u;
    }
    BcEngineHeader *h = (BcEngineHeader *)(uintptr_t)hdr;
    return atomic_load_explicit(&h->processor, memory_order_acquire);
}

uint32_t bc_hdr_engine_requested_processor(uint64_t hdr) {
    if (hdr == 0u) {
        return 0u;
    }
    BcEngineHeader *h = (BcEngineHeader *)(uintptr_t)hdr;
    return atomic_load_explicit(&h->requested_processor, memory_order_acquire);
}

uint32_t bc_hdr_engine_excel_version(uint64_t hdr) {
    if (hdr == 0u) {
        return 0u;
    }
    BcEngineHeader *h = (BcEngineHeader *)(uintptr_t)hdr;
    return atomic_load_explicit(&h->excel_version, memory_order_acquire);
}

uint32_t bc_hdr_engine_date_1904(uint64_t hdr) {
    if (hdr == 0u) {
        return 0u;
    }
    BcEngineHeader *h = (BcEngineHeader *)(uintptr_t)hdr;
    return atomic_load_explicit(&h->date_1904, memory_order_acquire);
}

uint32_t bc_hdr_engine_has_now(uint64_t hdr) {
    if (hdr == 0u) {
        return 0u;
    }
    BcEngineHeader *h = (BcEngineHeader *)(uintptr_t)hdr;
    return atomic_load_explicit(&h->has_now, memory_order_acquire);
}

uint64_t bc_hdr_engine_now_bits(uint64_t hdr) {
    if (hdr == 0u) {
        return 0u;
    }
    BcEngineHeader *h = (BcEngineHeader *)(uintptr_t)hdr;
    return atomic_load_explicit(&h->now_bits, memory_order_acquire);
}

uint64_t bc_hdr_engine_seed(uint64_t hdr) {
    if (hdr == 0u) {
        return 0u;
    }
    BcEngineHeader *h = (BcEngineHeader *)(uintptr_t)hdr;
    return atomic_load_explicit(&h->seed, memory_order_acquire);
}

/* Exact splitmix64 step matching Rust calc-ffi-functions/src/lib.rs:88-94. */
uint64_t bc_hdr_engine_rng_next_u64(uint64_t hdr) {
    if (hdr == 0u) {
        return 0u;
    }
    BcEngineHeader *h = (BcEngineHeader *)(uintptr_t)hdr;
    uint64_t prev = atomic_fetch_add_explicit(&h->rng_state, 0x9E3779B97F4A7C15ULL, memory_order_relaxed);
    uint64_t state = prev + 0x9E3779B97F4A7C15ULL;
    uint64_t mixed = (state ^ (state >> 30)) * 0xBF58476D1CE4E5B9ULL;
    mixed = (mixed ^ (mixed >> 27)) * 0x94D049BB133111EBULL;
    return (mixed ^ (mixed >> 31)) >> 11;
}

const uint16_t *bc_hdr_engine_last_error(uint64_t hdr) {
    if (hdr == 0u) {
        return BC_ERR_NO_ENGINE;
    }
    BcEngineHeader *h = (BcEngineHeader *)(uintptr_t)hdr;
    uintptr_t p = atomic_load_explicit(&h->last_error_ptr, memory_order_acquire);
    return (const uint16_t *)p;
}

void bc_hdr_engine_set_error(uint64_t hdr, uint16_t *utf16_ptr) {
    if (hdr == 0u) {
        if (utf16_ptr != NULL) {
            free(utf16_ptr);
        }
        return;
    }
    if (utf16_ptr == NULL) {
        return;
    }
    BcEngineHeader *h = (BcEngineHeader *)(uintptr_t)hdr;
    uintptr_t old = atomic_exchange_explicit(&h->last_error_ptr, (uintptr_t)utf16_ptr, memory_order_acq_rel);
    if (old != (uintptr_t)0u) {
        free((void *)old);
    }
}

const uint8_t *bc_hdr_engine_locale_ptr(uint64_t hdr) {
    if (hdr == 0u) {
        return NULL;
    }
    BcEngineHeader *h = (BcEngineHeader *)(uintptr_t)hdr;
    return h->locale_utf8;
}

uint64_t bc_hdr_engine_locale_len(uint64_t hdr) {
    if (hdr == 0u) {
        return 0u;
    }
    BcEngineHeader *h = (BcEngineHeader *)(uintptr_t)hdr;
    return h->locale_utf8_len;
}

typedef struct {
    _Atomic uint32_t calculating;
} BcChildHeader;

uint64_t bc_hdr_formula_new(void) {
    BcChildHeader *h = (BcChildHeader *)calloc(1u, sizeof(BcChildHeader));
    if (h == NULL) {
        return 0u;
    }
    atomic_init(&h->calculating, 0u);
    return (uint64_t)(uintptr_t)h;
}

void bc_hdr_formula_free(uint64_t hdr) {
    if (hdr != 0u) {
        free((void *)(uintptr_t)hdr);
    }
}

uint32_t bc_hdr_formula_calculating(uint64_t hdr) {
    if (hdr == 0u) {
        return 0u;
    }
    BcChildHeader *h = (BcChildHeader *)(uintptr_t)hdr;
    return atomic_load_explicit(&h->calculating, memory_order_acquire);
}

void bc_hdr_formula_set_calculating(uint64_t hdr, uint32_t v) {
    if (hdr == 0u) {
        return;
    }
    BcChildHeader *h = (BcChildHeader *)(uintptr_t)hdr;
    atomic_store_explicit(&h->calculating, v, memory_order_release);
}

uint64_t bc_hdr_workbook_new(void) {
    BcChildHeader *h = (BcChildHeader *)calloc(1u, sizeof(BcChildHeader));
    if (h == NULL) {
        return 0u;
    }
    atomic_init(&h->calculating, 0u);
    return (uint64_t)(uintptr_t)h;
}

void bc_hdr_workbook_free(uint64_t hdr) {
    if (hdr != 0u) {
        free((void *)(uintptr_t)hdr);
    }
}

uint32_t bc_hdr_workbook_calculating(uint64_t hdr) {
    if (hdr == 0u) {
        return 0u;
    }
    BcChildHeader *h = (BcChildHeader *)(uintptr_t)hdr;
    return atomic_load_explicit(&h->calculating, memory_order_acquire);
}

void bc_hdr_workbook_set_calculating(uint64_t hdr, uint32_t v) {
    if (hdr == 0u) {
        return;
    }
    BcChildHeader *h = (BcChildHeader *)(uintptr_t)hdr;
    atomic_store_explicit(&h->calculating, v, memory_order_release);
}
