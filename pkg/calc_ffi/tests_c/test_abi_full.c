/* Chunk 5 Gate G5: Comprehensive End-to-End C11 ABI Test Suite
 *
 * Includes ONLY the official $DNACALC_ROOT headers + dnacalc_rt_last_trap_code
 * (Guardrail #3) and exercises ALL 52 portable native dna_* C ABI symbols across
 * Layers 1, 2, and 3 against BOTH libdnacalc.so and libdnacalc.a.
 *
 * Compile with:
 *   cc -std=c11 -Wall -Wextra -Werror -pedantic -pthread \
 *      -I "$DNACALC_ROOT/crates/calc-ffi-functions/include" \
 *      -I "$DNACALC_ROOT/crates/calc-ffi-formulas/include" \
 *      -I "$DNACALC_ROOT/crates/calc-hosting-ffi/include" \
 *      pkg/calc_ffi/tests_c/test_abi_full.c ...
 */

#include <dnacalc_functions.h>
#include <dnacalc_formulas.h>
#include <dnacalc.h>

#include <math.h>
#include <pthread.h>
#include <stdatomic.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

extern uint32_t dnacalc_rt_last_trap_code(void);

static int g_passed = 0;
static int g_failed = 0;

static uint64_t f64_to_bits(double x) {
    uint64_t bits = 0;
    memcpy(&bits, &x, sizeof(bits));
    return bits;
}

static double bits_to_f64(uint64_t bits) {
    double x = 0.0;
    memcpy(&x, &bits, sizeof(x));
    return x;
}

static int utf16_eq_ascii(const dna_char *u16, size_t len, const char *ascii) {
    if (u16 == NULL || ascii == NULL) return 0;
    size_t alen = strlen(ascii);
    if (len != alen) return 0;
    for (size_t i = 0; i < alen; i++) {
        if (u16[i] != (dna_char)(unsigned char)ascii[i]) return 0;
    }
    return 1;
}

static int utf16_cstr_eq_ascii(const dna_char *u16, const char *ascii) {
    if (u16 == NULL || ascii == NULL) return 0;
    return utf16_eq_ascii(u16, dna_length(u16), ascii);
}

static void print_u16_err(const dna_char *u16) {
    if (u16 == NULL) {
        fputs("<NULL>", stderr);
        return;
    }
    char buf[512];
    size_t n = dna_length(u16);
    if (dna_to_utf8(u16, n, buf, sizeof(buf), NULL) == DNA_OK) {
        fputs(buf, stderr);
    } else {
        fprintf(stderr, "<utf16 len=%zu>", n);
    }
}

#define CHECK(cond, label)                                                      \
    do {                                                                        \
        if (cond) {                                                             \
            g_passed++;                                                         \
        } else {                                                                \
            g_failed++;                                                         \
            fprintf(stderr, "FAIL [%s:%d] %s\n", __FILE__, __LINE__, (label)); \
        }                                                                       \
    } while (0)

#define CHECK_TRAP_ZERO(label)                                                  \
    do {                                                                        \
        uint32_t _t = dnacalc_rt_last_trap_code();                              \
        if (_t == 0u) {                                                         \
            g_passed++;                                                         \
        } else {                                                                \
            g_failed++;                                                         \
            fprintf(stderr, "FAIL [%s:%d] %s: trap_code=%u (expected 0)\n",     \
                    __FILE__, __LINE__, (label), _t);                           \
        }                                                                       \
    } while (0)

/* =========================================================================
 * LAYER 1 TESTS (14 symbols)
 * ========================================================================= */

typedef struct LaterSettings {
    uint32_t size;
    uint32_t date_1904;
    const dna_char *locale;
    double now;
    uint64_t seed;
    uint32_t processor;
    uint32_t excel_version;
    uint32_t extra[2];
} LaterSettings;

static int32_t new_engine_later(uint32_t sz, uint32_t proc, uint32_t ver,
                                uint32_t e0, uint32_t e1, dna_engine **out) {
    LaterSettings s;
    memset(&s, 0, sizeof(s));
    s.size = sz;
    s.date_1904 = 0;
    s.locale = u"en-ZA";
    s.now = 46000.5;
    s.seed = 7;
    s.processor = proc;
    s.excel_version = ver;
    s.extra[0] = e0;
    s.extra[1] = e1;
    *out = NULL;
    return dna_engine_new((const dna_settings *)&s, out);
}

static uint64_t call_ln_bits(dna_engine *eng) {
    dna_value arg = dna_number(bits_to_f64(UINT64_C(0x420be30a078fed72)));
    const dna_table *t = NULL;
    int32_t st = dna_call(eng, u"LN", &arg, 1, &t);
    CHECK(st == DNA_OK && t != NULL && t->rows == 1 && t->columns == 1 &&
          t->cells[0].kind == DNA_NUMBER, "L1 dna_call LN");
    uint64_t bits = (st == DNA_OK && t != NULL) ? f64_to_bits(t->cells[0].as.number) : 0;
    dna_free(t);
    return bits;
}

static void test_layer1_settings_processor_version(void) {
    /* 1. dna_version */
    CHECK(dna_version() == 1u, "dna_version == 1");

    /* 2. Versioned dna_settings (32 B, 40 B, 48 B zero/non-zero tail, <32, >4096) */
    uint32_t first = (uint32_t)offsetof(LaterSettings, processor);
    uint32_t today = (uint32_t)sizeof(dna_settings);
    uint32_t later = (uint32_t)sizeof(LaterSettings);
    CHECK(first == 32u && today == 40u && later == 48u, "settings sizes 32/40/48");

    dna_engine *e = NULL;
    CHECK(new_engine_later(first, 0, 0, 0, 0, &e) == DNA_OK && e != NULL, "settings 32B zero tail");
    dna_engine_free(e);
    CHECK(new_engine_later(first, 0, 0, 3, 3, &e) == DNA_OK && e != NULL, "settings 32B ignores tail");
    dna_engine_free(e);
    CHECK(new_engine_later(today, 0, 0, 3, 3, &e) == DNA_OK && e != NULL, "settings 40B ignores tail");
    dna_engine_free(e);
    CHECK(new_engine_later(later, 0, 0, 0, 0, &e) == DNA_OK && e != NULL, "settings 48B zero tail");
    dna_engine_free(e);
    CHECK(new_engine_later(later, 0, 0, 3, 0, &e) == DNA_REFUSED && e == NULL, "settings 48B non-zero tail[0]");
    CHECK(new_engine_later(later, 0, 0, 0, 1, &e) == DNA_REFUSED && e == NULL, "settings 48B non-zero tail[1]");

    uint32_t bad_sizes[] = {0u, 4u, 31u, 4097u, 1u << 20};
    for (size_t i = 0; i < sizeof(bad_sizes) / sizeof(bad_sizes[0]); i++) {
        CHECK(new_engine_later(bad_sizes[i], 0, 0, 0, 0, &e) == DNA_BAD_ARGUMENT && e == NULL,
              "settings invalid size");
    }

    /* Non-finite now in settings */
    dna_settings bad_now;
    memset(&bad_now, 0, sizeof(bad_now));
    bad_now.size = sizeof(bad_now);
    bad_now.now = bits_to_f64(UINT64_C(0x7ff8000000000000)); /* NaN */
    CHECK(dna_engine_new(&bad_now, &e) == DNA_BAD_ARGUMENT && e == NULL, "settings NaN now rejected");
    bad_now.now = bits_to_f64(UINT64_C(0x7ff0000000000000)); /* +Inf */
    CHECK(dna_engine_new(&bad_now, &e) == DNA_BAD_ARGUMENT && e == NULL, "settings +Inf now rejected");
    bad_now.now = bits_to_f64(UINT64_C(0xfff0000000000000)); /* -Inf */
    CHECK(dna_engine_new(&bad_now, &e) == DNA_BAD_ARGUMENT && e == NULL, "settings -Inf now rejected");

    /* Null engine out-pointer */
    CHECK(dna_engine_new(NULL, NULL) == DNA_BAD_ARGUMENT, "dna_engine_new NULL out");
    CHECK(dna_engine_free(NULL) == DNA_OK, "dna_engine_free(NULL) == DNA_OK");

    /* 3. Processor selection: INTEL vs AMD 1-ULP LN + THIS + DEFAULT */
    CHECK(dna_processor(NULL) == 0u, "dna_processor(NULL) == 0");
    CHECK(new_engine_later(today, DNA_PROCESSOR_INTEL, 0, 0, 0, &e) == DNA_OK && e != NULL, "engine INTEL");
    CHECK(dna_processor(e) == DNA_PROCESSOR_INTEL, "dna_processor == INTEL");
    CHECK(call_ln_bits(e) == UINT64_C(0x40376deebfb7f46d), "L1 INTEL LN 1-ULP bits");
    dna_engine_free(e);

    CHECK(new_engine_later(today, DNA_PROCESSOR_AMD, 0, 0, 0, &e) == DNA_OK && e != NULL, "engine AMD");
    CHECK(dna_processor(e) == DNA_PROCESSOR_AMD, "dna_processor == AMD");
    CHECK(call_ln_bits(e) == UINT64_C(0x40376deebfb7f46e), "L1 AMD LN 1-ULP bits");
    dna_engine_free(e);

    int32_t this_st = new_engine_later(today, DNA_PROCESSOR_THIS, 0, 0, 0, &e);
    CHECK(this_st == DNA_OK || this_st == DNA_REFUSED, "engine THIS OK or REFUSED");
    if (this_st == DNA_OK) {
        CHECK(dna_processor(e) == DNA_PROCESSOR_THIS, "dna_processor == THIS");
        uint64_t this_bits = call_ln_bits(e);
        CHECK(this_bits == UINT64_C(0x40376deebfb7f46d) || this_bits == UINT64_C(0x40376deebfb7f46e),
              "L1 THIS LN valid x87 bits");
        dna_engine_free(e);
    }
#if defined(__APPLE__) && (defined(__aarch64__) || defined(__arm64__))
    uint32_t fallback_default = DNA_PROCESSOR_INTEL;
#else
    uint32_t fallback_default = DNA_PROCESSOR_AMD;
#endif
    uint32_t expected_default = (this_st == DNA_OK) ? DNA_PROCESSOR_THIS : fallback_default;
    CHECK(new_engine_later(first, DNA_PROCESSOR_DEFAULT, 0, 0, 0, &e) == DNA_OK, "engine DEFAULT 32B");
    CHECK(dna_processor(e) == expected_default, "DEFAULT 32B resolves to THIS/INTEL(mac)/AMD (never 0)");
    dna_engine_free(e);
    CHECK(new_engine_later(today, DNA_PROCESSOR_DEFAULT, 0, 0, 0, &e) == DNA_OK, "engine DEFAULT 40B");
    CHECK(dna_processor(e) == expected_default, "DEFAULT 40B resolves to THIS/INTEL(mac)/AMD (never 0)");
    dna_engine_free(e);
    CHECK(new_engine_later(today, 4u, 0, 0, 0, &e) == DNA_REFUSED && e == NULL, "unknown processor 4 REFUSED");

    /* 4. excel_version 2609 vs 2610/2612 on DATE(10000,0,31) */
    CHECK(dna_excel_version(NULL) == 0u, "dna_excel_version(NULL) == 0");
    dna_value date_args[3] = { dna_number(10000.0), dna_number(0.0), dna_number(31.0) };

    CHECK(new_engine_later(today, 0, 2609u, 0, 0, &e) == DNA_OK, "engine excel_version 2609");
    CHECK(dna_excel_version(e) == 2609u, "dna_excel_version == 2609");
    const dna_table *t = NULL;
    CHECK(dna_call(e, u"DATE", date_args, 3, &t) == DNA_OK && t != NULL, "DATE(10000,0,31) in 2609");
    if (t != NULL) {
        CHECK(t->cells[0].kind == DNA_NUMBER && t->cells[0].as.number == 2958465.0,
              "DATE(10000,0,31) in 2609 == 2958465.0");
        dna_free(t);
    }
    dna_engine_free(e);

    uint32_t newer_asked[2] = { 2610u, 0u };
    uint32_t newer_used[2]  = { 2610u, 2612u };
    for (int i = 0; i < 2; i++) {
        CHECK(new_engine_later(today, 0, newer_asked[i], 0, 0, &e) == DNA_OK, "engine excel_version 2610/0");
        CHECK(dna_excel_version(e) == newer_used[i], "dna_excel_version == 2610/2612");
        t = NULL;
        CHECK(dna_call(e, u"DATE", date_args, 3, &t) == DNA_OK && t != NULL, "DATE(10000,0,31) in 2610/2612");
        if (t != NULL) {
            CHECK(t->cells[0].kind == DNA_ERROR && t->cells[0].as.integer == 2036,
                  "DATE(10000,0,31) in 2610/2612 == #NUM! (2036)");
            dna_free(t);
        }
        dna_engine_free(e);
    }
    CHECK(new_engine_later(today, 0, 2600u, 0, 0, &e) == DNA_REFUSED && e == NULL, "unknown excel_version 2600 REFUSED");

    CHECK_TRAP_ZERO("after L1 settings/processor/version");
}

static void test_layer1_utf16_utf8_copy_values_errors(void) {
    /* dna_last_error(NULL) == "no engine" (len 9) */
    const dna_char *no_eng = dna_last_error(NULL);
    CHECK(no_eng != NULL && dna_length(no_eng) == 9 && utf16_cstr_eq_ascii(no_eng, "no engine"),
          "dna_last_error(NULL) == 'no engine'");

    /* dna_length */
    CHECK(dna_length(NULL) == 0u, "dna_length(NULL) == 0");
    CHECK(dna_length(u"") == 0u, "dna_length(empty) == 0");
    CHECK(dna_length(u"BloodCell") == 9u, "dna_length('BloodCell') == 9");

    /* dna_copy (memmove overlap forward, backward, self, NULL/0) */
    unsigned char buf[12] = { 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11 };
    dna_copy(buf + 2, buf, 6);
    CHECK(buf[0] == 0 && buf[1] == 1 && buf[2] == 0 && buf[3] == 1 &&
          buf[4] == 2 && buf[5] == 3 && buf[6] == 4 && buf[7] == 5 && buf[8] == 8,
          "dna_copy forward overlap");
    dna_copy(buf, buf + 2, 6);
    CHECK(buf[0] == 0 && buf[1] == 1 && buf[2] == 2 && buf[3] == 3 &&
          buf[4] == 4 && buf[5] == 5, "dna_copy backward overlap");
    dna_copy(buf, buf, 6);
    CHECK(buf[0] == 0 && buf[5] == 5, "dna_copy self overlap");
    dna_copy(NULL, buf, 4);
    dna_copy(buf, NULL, 4);
    dna_copy(buf, buf + 1, 0);

    /* dna_from_utf8 & dna_to_utf8: exact two-call, too-small-by-1, invalid UTF-8/UTF-16 */
    const char from_u8[] = "a\xC3\xA9\xF0\x9F\x98\x80"; /* a + U+00E9 + U+1F600 (7 bytes, 4 UTF-16 units) */
    size_t len = 999;
    dna_char u16_small[4] = { 9, 9, 9, 9 };
    CHECK(dna_from_utf8(from_u8, NULL, 0, &len) == DNA_OK && len == 4u, "dna_from_utf8 length query");
    CHECK(dna_from_utf8(from_u8, NULL, 5, &len) == DNA_BAD_ARGUMENT, "dna_from_utf8 NULL to with room>0");
    CHECK(dna_from_utf8(from_u8, u16_small, 4, &len) == DNA_BAD_ARGUMENT && len == 4u && u16_small[0] == 0,
          "dna_from_utf8 too-small-by-1 zeroes to[0]");
    dna_char u16_fit[5] = { 9, 9, 9, 9, 9 };
    CHECK(dna_from_utf8(from_u8, u16_fit, 5, NULL) == DNA_OK, "dna_from_utf8 exact fit");
    CHECK(u16_fit[0] == 0x0061 && u16_fit[1] == 0x00E9 &&
          u16_fit[2] == 0xD83D && u16_fit[3] == 0xDE00 && u16_fit[4] == 0,
          "dna_from_utf8 exact UTF-16 units");
    CHECK(dna_from_utf8("\xE9", u16_fit, 5, &len) == DNA_REFUSED, "dna_from_utf8 invalid UTF-8 REFUSED");
    CHECK(dna_from_utf8(NULL, u16_fit, 5, &len) == DNA_BAD_ARGUMENT, "dna_from_utf8 NULL from");

    char u8_back[8];
    memset(u8_back, 0x5A, sizeof(u8_back));
    CHECK(dna_to_utf8(u16_fit, 4, NULL, 0, &len) == DNA_OK && len == 7u, "dna_to_utf8 length query");
    CHECK(dna_to_utf8(u16_fit, 4, NULL, 8, &len) == DNA_BAD_ARGUMENT, "dna_to_utf8 NULL to with room>0");
    CHECK(dna_to_utf8(u16_fit, 4, u8_back, 7, &len) == DNA_BAD_ARGUMENT && len == 7u && u8_back[0] == '\0',
          "dna_to_utf8 too-small-by-1 zeroes to[0]");
    CHECK(dna_to_utf8(u16_fit, 4, u8_back, 8, &len) == DNA_OK && len == 7u &&
          strcmp(u8_back, from_u8) == 0, "dna_to_utf8 exact round-trip");
    CHECK(dna_to_utf8(u16_fit, 3, u8_back, 8, &len) == DNA_REFUSED, "dna_to_utf8 unpaired surrogate REFUSED");
    CHECK(dna_to_utf8(NULL, 1, u8_back, 8, &len) == DNA_BAD_ARGUMENT, "dna_to_utf8 NULL from with units>0");

    /* Raw UTF-16 fidelity vs API string surrogate rejection */
    dna_engine *eng = NULL;
    CHECK(dna_engine_new(NULL, &eng) == DNA_OK && eng != NULL, "L1 engine_new default");

    const dna_char raw_units[6] = { 0x0041, 0x0000, 0xD83D, 0xDE00, 0xD83D, 0x00E9 };
    dna_value cat_args[2];
    cat_args[0] = dna_empty();
    cat_args[0].kind = DNA_TEXT;
    cat_args[0].length = 6;
    cat_args[0].as.text = raw_units;
    cat_args[1] = dna_empty();
    cat_args[1].kind = DNA_TEXT;
    cat_args[1].length = 1;
    cat_args[1].as.text = raw_units;
    const dna_table *t = NULL;
    CHECK(dna_call(eng, u"CONCATENATE", cat_args, 2, &t) == DNA_OK && t != NULL, "CONCATENATE raw UTF-16");
    if (t != NULL) {
        const dna_char expected[7] = { 0x0041, 0x0000, 0xD83D, 0xDE00, 0xD83D, 0x00E9, 0x0041 };
        CHECK(t->cells[0].kind == DNA_TEXT && t->cells[0].length == 7u &&
              memcmp(t->cells[0].as.text, expected, sizeof(expected)) == 0 &&
              t->cells[0].as.text[7] == 0u,
              "raw UTF-16 embedded NUL + emoji + lone surrogate + trailing NUL preserved");
        dna_free(t);
    }

    const dna_char bad_fn[3] = { 0x0053, 0xD83D, 0x0000 };
    t = NULL;
    CHECK(dna_call(eng, bad_fn, NULL, 0, &t) == DNA_BAD_ARGUMENT, "API lone surrogate rejected");
    CHECK(utf16_cstr_eq_ascii(dna_last_error(eng), "a text has half of a surrogate pair"),
          "API lone surrogate exact error message");

    /* Upstream calc-ffi-functions/tests/text.rs: an_element_of_an_array_takes_text_of_255_units (86dabc17d) */
    {
        dna_char long_u[256];
        dna_char most_u[255];
        const dna_char key_u[1] = { 0x006B };
        for (size_t i = 0; i < 256; i++) long_u[i] = 0x0078;
        for (size_t i = 0; i < 255; i++) most_u[i] = 0x0078;

        dna_value v_long = dna_empty();
        v_long.kind = DNA_TEXT;
        v_long.length = 256u;
        v_long.as.text = long_u;

        dna_value v_most = dna_empty();
        v_most.kind = DNA_TEXT;
        v_most.length = 255u;
        v_most.as.text = most_u;

        dna_value v_key = dna_empty();
        v_key.kind = DNA_TEXT;
        v_key.length = 1u;
        v_key.as.text = key_u;

        dna_value texts_cells[3] = { v_long, v_most, v_key };
        dna_table texts_tbl = { 3u, 1u, texts_cells };
        dna_value v_texts = dna_empty();
        v_texts.kind = DNA_ARRAY;
        v_texts.as.array = &texts_tbl;

        dna_value names_cells[2] = { v_key, v_most };
        dna_table names_tbl = { 2u, 1u, names_cells };
        dna_value v_names = dna_empty();
        v_names.kind = DNA_ARRAY;
        v_names.as.array = &names_tbl;

        struct {
            const dna_char *fn_name;
            dna_value args[2];
            size_t exp_n;
            int64_t exp[3];
            const char *label;
        } cases[5] = {
            { u"IFERROR",   { v_texts, v_key  }, 3u, {     1, 255, 1 }, "IFERROR(array(texts), key) -> [1,255,1]" },
            { u"IFNA",      { v_texts, v_key  }, 3u, { -2015, 255, 1 }, "IFNA(array(texts), key) -> [-2015,255,1]" },
            { u"IFERROR",   { v_texts, v_long }, 3u, { -2015, 255, 1 }, "IFERROR(array(texts), long) -> [-2015,255,1]" },
            { u"IFERROR",   { v_long,  v_texts}, 1u, {   256,   0, 0 }, "IFERROR(long, array(texts)) -> [256]" },
            { u"HYPERLINK", { v_names, v_names}, 2u, {     1,   1, 0 }, "HYPERLINK(array(names), array(names)) -> [1,1]" },
        };

        for (size_t ci = 0; ci < 5; ci++) {
            const dna_table *ans = NULL;
            int32_t st = dna_call(eng, cases[ci].fn_name, cases[ci].args, 2u, &ans);
            CHECK(st == DNA_OK && ans != NULL, cases[ci].label);
            if (st == DNA_OK && ans != NULL) {
                size_t n = (size_t)ans->rows * (size_t)ans->columns;
                const dna_value *cells = ans->cells;
                if (n == 1u && cells[0].kind == DNA_ARRAY && cells[0].as.array != NULL) {
                    const dna_table *held = cells[0].as.array;
                    n = (size_t)held->rows * (size_t)held->columns;
                    cells = held->cells;
                }
                int match = (n == cases[ci].exp_n);
                for (size_t k = 0; match && k < n; k++) {
                    int64_t got = 0;
                    if (cells[k].kind == DNA_TEXT) {
                        got = (int64_t)cells[k].length;
                    } else if (cells[k].kind == DNA_ERROR) {
                        got = -cells[k].as.integer;
                    } else {
                        match = 0;
                        break;
                    }
                    if (got != cases[ci].exp[k]) match = 0;
                }
                CHECK(match, cases[ci].label);
                dna_free(ans);
            }
        }
    }

    /* Bit-exact -0.0 preservation & NaN/Inf rejection */
    dna_value neg0_args[3] = {
        dna_bool(1),
        dna_number(bits_to_f64(UINT64_C(0x8000000000000000))),
        dna_number(1.0)
    };
    t = NULL;
    CHECK(dna_call(eng, u"IF", neg0_args, 3, &t) == DNA_OK && t != NULL, "dna_call IF(TRUE, -0.0, 1)");
    if (t != NULL) {
        CHECK(t->cells[0].kind == DNA_NUMBER &&
              f64_to_bits(t->cells[0].as.number) == UINT64_C(0x8000000000000000),
              "L1 dna_call preserves -0.0 bit-exact");
        dna_free(t);
    }
    uint64_t non_finite[3] = {
        UINT64_C(0x7ff8000000000000),
        UINT64_C(0x7ff0000000000000),
        UINT64_C(0xfff0000000000000)
    };
    for (int i = 0; i < 3; i++) {
        dna_value nf = dna_number(bits_to_f64(non_finite[i]));
        CHECK(dna_call(eng, u"ABS", &nf, 1, &t) == DNA_BAD_ARGUMENT, "L1 non-finite DNA_NUMBER rejected");
        dna_value nfd = nf;
        nfd.kind = DNA_DATE;
        CHECK(dna_call(eng, u"ABS", &nfd, 1, &t) == DNA_BAD_ARGUMENT, "L1 non-finite DNA_DATE rejected");
    }

    /* All 14 Excel error codes round-trip + invalid error code rejection */
    static const int64_t all_errors[14] = {
        2000, 2007, 2015, 2023, 2029, 2036, 2042,
        2043, 2045, 2046, 2047, 2049, 2050, 2051
    };
    for (size_t i = 0; i < 14; i++) {
        dna_value ev = dna_empty();
        ev.kind = DNA_ERROR;
        ev.as.integer = all_errors[i];
        dna_value if_args[3] = { dna_bool(1), ev, dna_number(0.0) };
        t = NULL;
        CHECK(dna_call(eng, u"IF", if_args, 3, &t) == DNA_OK && t != NULL, "L1 error code round-trip call");
        if (t != NULL) {
            CHECK(t->cells[0].kind == DNA_ERROR && t->cells[0].as.integer == all_errors[i],
                  "L1 error code exact value");
            dna_free(t);
        }
    }
    dna_value bad_err = dna_empty();
    bad_err.kind = DNA_ERROR;
    bad_err.as.integer = 2001;
    CHECK(dna_call(eng, u"ISERROR", &bad_err, 1, &t) == DNA_BAD_ARGUMENT, "L1 invalid error code 2001 rejected");

    /* dna_functions (N x 7) & dna_parameters (PMT + 0-row RAND non-NULL cells Guardrail #1) */
    t = NULL;
    CHECK(dna_functions(eng, &t) == DNA_OK && t != NULL, "dna_functions");
    if (t != NULL) {
        CHECK(t->rows >= 500u && t->columns == 7u && t->cells != NULL, "dna_functions N>=500 x 7");
        dna_free(t);
    }
    t = NULL;
    CHECK(dna_parameters(eng, u"PMT", &t) == DNA_OK && t != NULL, "dna_parameters(PMT)");
    if (t != NULL) {
        CHECK(t->rows == 5u && t->columns == 4u && t->cells != NULL, "dna_parameters(PMT) == 5 x 4");
        dna_free(t);
    }
    t = NULL;
    CHECK(dna_parameters(eng, u"RAND", &t) == DNA_OK && t != NULL, "dna_parameters(RAND)");
    if (t != NULL) {
        CHECK(t->rows == 0u && t->columns == 4u && t->cells != NULL,
              "dna_parameters(RAND) == 0 x 4 with non-NULL cells (Guardrail #1)");
        dna_free(t);
    }

    /* DNA_ARRAY -> DNA_RANGE auto-promotion on COUNTIF + nested array rejection */
    dna_value pvals[3] = { dna_number(18.5), dna_number(21.99), dna_number(34.0) };
    dna_table ptbl = { 3, 1, pvals };
    dna_value cif_args[2] = { dna_array(&ptbl), dna_text(u">20") };
    t = NULL;
    CHECK(dna_call(eng, u"COUNTIF", cif_args, 2, &t) == DNA_OK && t != NULL, "COUNTIF DNA_ARRAY auto-promote");
    if (t != NULL) {
        CHECK(t->cells[0].kind == DNA_NUMBER && t->cells[0].as.number == 2.0,
              "COUNTIF(DNA_ARRAY, '>20') == 2.0");
        dna_free(t);
    }
    dna_value nested_elem = dna_array(&ptbl);
    dna_table outer_tbl = { 1, 1, &nested_elem };
    dna_value outer_arg = dna_array(&outer_tbl);
    CHECK(dna_call(eng, u"SUM", &outer_arg, 1, &t) == DNA_BAD_ARGUMENT, "nested DNA_ARRAY rejected");

    /* NULL pointer safety on L1 calls */
    CHECK(dna_call(NULL, u"PI", NULL, 0, &t) == DNA_BAD_ARGUMENT, "dna_call NULL engine");
    CHECK(dna_call(eng, NULL, NULL, 0, &t) == DNA_BAD_ARGUMENT, "dna_call NULL function");
    CHECK(dna_call(eng, u"PI", NULL, 0, NULL) == DNA_BAD_ARGUMENT, "dna_call NULL answer");
    CHECK(dna_call(eng, u"SUM", NULL, 1, &t) == DNA_BAD_ARGUMENT, "dna_call NULL args with count=1");
    t = NULL;
    CHECK(dna_call(eng, u"PI", NULL, 0, &t) == DNA_OK && t != NULL, "dna_call PI(NULL, 0)");
    dna_free(t);
    dna_free(NULL);
    CHECK(dna_functions(NULL, &t) == DNA_BAD_ARGUMENT, "dna_functions NULL engine");
    CHECK(dna_functions(eng, NULL) == DNA_BAD_ARGUMENT, "dna_functions NULL answer");
    CHECK(dna_parameters(NULL, u"PMT", &t) == DNA_BAD_ARGUMENT, "dna_parameters NULL engine");
    CHECK(dna_parameters(eng, NULL, &t) == DNA_BAD_ARGUMENT, "dna_parameters NULL fn");
    CHECK(dna_parameters(eng, u"PMT", NULL) == DNA_BAD_ARGUMENT, "dna_parameters NULL answer");

    dna_engine_free(eng);
    CHECK_TRAP_ZERO("after L1 utf16/utf8/copy/values/errors");
}

#if defined(__x86_64__) && (defined(__GNUC__) || defined(__clang__))
static void test_x86_64_host_fpu_guard(void) {
    dna_engine *eng = NULL;
    CHECK(dna_engine_new(NULL, &eng) == DNA_OK && eng != NULL, "FPU guard engine_new");

    uint16_t orig_cw = 0;
    uint32_t orig_mxcsr = 0;
    __asm__ volatile("fnstcw %0" : "=m"(orig_cw));
    __asm__ volatile("stmxcsr %0" : "=m"(orig_mxcsr));

    /* Delphi / _controlfp hostile state: unmasked x87 exceptions + SSE FTZ/DAZ */
    uint16_t hostile_cw = 0x0340u;
    uint32_t hostile_mxcsr = 0x9FC0u;
    __asm__ volatile("fnclex; fldcw %0; ldmxcsr %1" : : "m"(hostile_cw), "m"(hostile_mxcsr));

    dna_value sub = dna_number(bits_to_f64(UINT64_C(0x0000000000000001))); /* smallest subnormal */
    dna_value arg = dna_number(1.0);
    const dna_table *t = NULL;
    int32_t st1 = dna_call(eng, u"ATAN2", (dna_value[]){ arg, arg }, 2, &t);
    double atan_val = (st1 == DNA_OK && t != NULL) ? t->cells[0].as.number : 0.0;
    dna_free(t);

    t = NULL;
    int32_t st2 = dna_call(eng, u"ABS", &sub, 1, &t);
    uint64_t sub_bits = (st2 == DNA_OK && t != NULL) ? f64_to_bits(t->cells[0].as.number) : 0;
    dna_free(t);

    uint16_t after_cw = 0;
    uint32_t after_mxcsr = 0;
    __asm__ volatile("fnstcw %0" : "=m"(after_cw));
    __asm__ volatile("stmxcsr %0" : "=m"(after_mxcsr));

    /* Restore normal host FPU state before CHECK macros / printf. */
    __asm__ volatile("fnclex; fldcw %0; ldmxcsr %1" : : "m"(orig_cw), "m"(orig_mxcsr));

    CHECK(st1 == DNA_OK && fabs(atan_val - 0.7853981633974483) < 1e-15, "FPU guard ATAN2(1,1) == pi/4");
    CHECK(st2 == DNA_OK && sub_bits == UINT64_C(0x0000000000000001), "FPU guard preserves subnormal inside engine");
    CHECK(after_cw == hostile_cw, "FPU guard restored caller x87 CW 0x0340");
    CHECK((after_mxcsr & ~0x3Fu) == hostile_mxcsr, "FPU guard restored caller MXCSR 0x9FC0");

    dna_engine_free(eng);
    CHECK_TRAP_ZERO("after x86_64 host FPU guard");
}
#endif

/* =========================================================================
 * CROSS-THREAD PTHREAD TEST (DNA_WRONG_THREAD = 4)
 * ========================================================================= */

typedef struct ForeignThreadArgs {
    dna_engine *eng;
    dna_formula *fml;
    dna_workbook *book;
    int32_t st_call;
    int32_t st_fml;
    int32_t st_get;
    int32_t st_close;
    int32_t st_free;
    size_t err_len;
    int err_matches;
    uint32_t trap_code;
} ForeignThreadArgs;

static void *foreign_thread_worker(void *raw) {
    ForeignThreadArgs *a = (ForeignThreadArgs *)raw;
    const dna_table *t = NULL;
    a->st_call = dna_call(a->eng, u"PI", NULL, 0, &t);
    a->st_fml = dna_formula_value(a->fml, &t);
    a->st_get = dna_get(a->book, u"A1", &t);

    const dna_char *why = dna_last_error(a->eng);
    a->err_len = dna_length(why);
    a->err_matches = utf16_cstr_eq_ascii(why, "the engine belongs to other thread");

    /* Foreign free/close calls MUST return DNA_WRONG_THREAD without freeing. */
    dna_formula_free(a->fml);
    a->st_close = dna_workbook_close(a->book);
    a->st_free = dna_engine_free(a->eng);

    a->trap_code = dnacalc_rt_last_trap_code();
    return NULL;
}

static void test_pthread_wrong_thread(void) {
    dna_engine *eng = NULL;
    dna_formula *fml = NULL;
    dna_workbook *book = NULL;
    CHECK(dna_engine_new(NULL, &eng) == DNA_OK, "pthread engine_new");
    CHECK(dna_formula_new(eng, u"=1+2", &fml) == DNA_OK, "pthread formula_new");
    CHECK(dna_workbook_new(eng, &book) == DNA_OK, "pthread workbook_new");
    CHECK(dna_enter(book, u"A1", u"42") == DNA_OK, "pthread enter A1=42");

    ForeignThreadArgs args;
    memset(&args, 0, sizeof(args));
    args.eng = eng;
    args.fml = fml;
    args.book = book;

    pthread_t th;
    int rc = pthread_create(&th, NULL, foreign_thread_worker, &args);
    CHECK(rc == 0, "pthread_create succeeded");
    if (rc == 0) {
        pthread_join(th, NULL);
    }

    CHECK(args.st_call == DNA_WRONG_THREAD, "foreign thread dna_call == DNA_WRONG_THREAD (4)");
    CHECK(args.st_fml == DNA_WRONG_THREAD, "foreign thread dna_formula_value == DNA_WRONG_THREAD (4)");
    CHECK(args.st_get == DNA_WRONG_THREAD, "foreign thread dna_get == DNA_WRONG_THREAD (4)");
    CHECK(args.st_close == DNA_WRONG_THREAD, "foreign thread dna_workbook_close == DNA_WRONG_THREAD (4)");
    CHECK(args.st_free == DNA_WRONG_THREAD, "foreign thread dna_engine_free == DNA_WRONG_THREAD (4)");
    CHECK(args.err_len == 34u && args.err_matches,
          "foreign thread dna_last_error == 'the engine belongs to other thread' (len 34)");
    CHECK(args.trap_code == 0u, "foreign thread trap_code == 0");

    /* Engine, formula, and workbook MUST still be intact on creator thread! */
    const dna_table *t = NULL;
    CHECK(dna_formula_value(fml, &t) == DNA_OK && t != NULL && t->cells[0].as.number == 3.0,
          "creator thread formula intact after foreign thread no-op free");
    dna_free(t);
    t = NULL;
    CHECK(dna_get(book, u"A1", &t) == DNA_OK && t != NULL && t->cells[0].as.number == 42.0,
          "creator thread workbook intact after foreign thread no-op close");
    dna_free(t);

    CHECK(dna_engine_free(eng) == DNA_OK, "creator thread dna_engine_free == DNA_OK");
    CHECK_TRAP_ZERO("after pthread wrong_thread test");
}

/* =========================================================================
 * LAYER 2 TESTS (18 symbols)
 * ========================================================================= */

typedef struct L2UdfState {
    dna_engine *eng;
    dna_formula *active_f;
    dna_formula *sibling_f;
    double factor;
    int called;
    int illegal_free_ok;
    int illegal_text_rejected;
    int legal_call_ok;
    int legal_complete_ok;
    int legal_sibling_ok;
    int guardrail2_bad_name_refused;
    int guardrail2_good_name_bad_arg;
} L2UdfState;

static void DNA_API cb_scale(void *user, dna_call_context *call, const dna_value *args, uint32_t count) {
    const double *factor = (const double *)user;
    if (count != 1 || args[0].kind != DNA_NUMBER) return;
    dna_value out = dna_number(args[0].as.number * (*factor));
    dna_answer(call, &out);
}

static void DNA_API cb_silent(void *user, dna_call_context *call, const dna_value *args, uint32_t count) {
    (void)user;
    (void)call;
    (void)args;
    (void)count;
    /* Intentionally does not call dna_answer -> #VALUE! (2015) */
}

static void DNA_API cb_l2_reentry(void *user, dna_call_context *call, const dna_value *args, uint32_t count) {
    (void)args;
    (void)count;
    L2UdfState *st = (L2UdfState *)user;
    st->called++;

    /* Guardrail #2: empty UDF name MUST return DNA_REFUSED BEFORE 'calculating' check!
     * (Matches Rust calc-fml/src/callable.rs:632 CallableTable::register_at.) */
    int32_t st_bad = dna_define(st->eng, u"", cb_silent, NULL);
    st->guardrail2_bad_name_refused = (st_bad == DNA_REFUSED);

    /* Valid name while calculating MUST return DNA_BAD_ARGUMENT ("the engine is calculating"). */
    int32_t st_good = dna_define(st->eng, u"OTHER_FN", cb_silent, NULL);
    st->guardrail2_good_name_bad_arg =
        (st_good == DNA_BAD_ARGUMENT) &&
        utf16_cstr_eq_ascii(dna_last_error(st->eng), "the engine is calculating");

    /* Illegal re-entrancy: free active formula & free engine MUST NOT free and return BAD_ARGUMENT. */
    dna_formula_free(st->active_f);
    int f_err = utf16_cstr_eq_ascii(dna_last_error(st->eng), "the formula is calculating");
    int32_t st_efree = dna_engine_free(st->eng);
    int e_err = (st_efree == DNA_BAD_ARGUMENT) &&
                utf16_cstr_eq_ascii(dna_last_error(st->eng), "the engine is calculating");
    st->illegal_free_ok = (f_err && e_err);

    int32_t st_txt = dna_formula_text(st->active_f, u"=1");
    st->illegal_text_rejected = (st_txt == DNA_BAD_ARGUMENT);

    /* Legal re-entrancy: dna_call, dna_complete, and sibling formula evaluation! */
    dna_value sum_args[2] = { dna_number(10.0), dna_number(5.0) };
    const dna_table *t = NULL;
    if (dna_call(st->eng, u"SUM", sum_args, 2, &t) == DNA_OK && t != NULL) {
        st->legal_call_ok = (t->cells[0].kind == DNA_NUMBER && t->cells[0].as.number == 15.0);
        dna_free(t);
    }
    t = NULL;
    if (dna_complete(st->eng, u"=XLO", 4, &t) == DNA_OK && t != NULL) {
        st->legal_complete_ok = (t->rows >= 1u && t->columns == 5u);
        dna_free(t);
    }
    t = NULL;
    if (dna_formula_value(st->sibling_f, &t) == DNA_OK && t != NULL) {
        st->legal_sibling_ok = (t->cells[0].kind == DNA_NUMBER && t->cells[0].as.number == 99.0);
        dna_free(t);
    }

    dna_value ans = dna_number(77.0);
    dna_answer(call, &ans);
}

static void test_layer2_formulas_and_udfs(void) {
    dna_engine *eng = NULL;
    CHECK(dna_engine_new(NULL, &eng) == DNA_OK, "L2 engine_new");

    dna_formula *f = NULL;
    const dna_table *t = NULL;

    /* dna_formula_new / place / text / set / name / value / shown / problems / steps / part / reads */
    CHECK(dna_formula_new(eng, u"=ROW()*10+COLUMN()", &f) == DNA_OK && f != NULL, "dna_formula_new");
    CHECK(dna_formula_place(f, u"C5") == DNA_OK, "dna_formula_place C5");
    CHECK(dna_formula_place(f, u"A1:B2") != DNA_OK, "dna_formula_place rejects multi-cell");
    CHECK(dna_formula_value(f, &t) == DNA_OK && t != NULL && t->cells[0].as.number == 53.0,
          "ROW()*10+COLUMN() at C5 == 53");
    dna_free(t);

    /* dna_formula_set: -0.0 MUST flush to +0.0 (B1-6), auto-creates sheets, rejects inverted range */
    dna_value neg0 = dna_number(bits_to_f64(UINT64_C(0x8000000000000000)));
    CHECK(dna_formula_set(f, u"A1", &neg0, 1) == DNA_OK, "dna_formula_set -0.0");
    CHECK(dna_formula_text(f, u"=A1") == DNA_OK, "dna_formula_text =A1");
    t = NULL;
    CHECK(dna_formula_value(f, &t) == DNA_OK && t != NULL && t->cells[0].kind == DNA_NUMBER,
          "dna_formula_value =A1");
    if (t != NULL) {
        CHECK(f64_to_bits(t->cells[0].as.number) == UINT64_C(0x0000000000000000),
              "L2 dna_formula_set flushes -0.0 to +0.0 (B1-6)");
        dna_free(t);
    }

    dna_value inv[4] = { dna_number(1), dna_number(2), dna_number(3), dna_number(4) };
    CHECK(dna_formula_set(f, u"B2:A1", inv, 4) != DNA_OK, "dna_formula_set rejects inverted range B2:A1");

    dna_value sheet_vals[2] = { dna_number(100.0), dna_number(0.25) };
    CHECK(dna_formula_set(f, u"Rates!A1:B1", sheet_vals, 2) == DNA_OK, "dna_formula_set auto-creates sheet Rates");
    CHECK(dna_formula_name(f, u"Rate", u"=Rates!$B$1") == DNA_OK, "dna_formula_name Rate");
    CHECK(dna_formula_text(f, u"=IF(TRUE, Rates!A1*Rate, 1+2)") == DNA_OK, "dna_formula_text IF");

    t = NULL;
    CHECK(dna_formula_shown(f, u"#,##0.00", &t) == DNA_OK && t != NULL, "dna_formula_shown");
    if (t != NULL) {
        CHECK(t->cells[0].kind == DNA_TEXT && utf16_eq_ascii(t->cells[0].as.text, t->cells[0].length, "25.00"),
              "dna_formula_shown == '25.00'");
        dna_free(t);
    }

    /* dna_formula_problems on valid formula: 0 rows, non-NULL cells */
    t = NULL;
    CHECK(dna_formula_problems(f, &t) == DNA_OK && t != NULL && t->rows == 0u && t->columns == 3u && t->cells != NULL,
          "dna_formula_problems 0 rows non-NULL cells");
    dna_free(t);

    /* dna_formula_steps: untaken branch 1+2 has DNA_MISSING */
    t = NULL;
    CHECK(dna_formula_steps(f, &t) == DNA_OK && t != NULL && t->rows >= 3u && t->columns == 4u,
          "dna_formula_steps IF");
    if (t != NULL) {
        int found_missing = 0;
        for (uint32_t r = 0; r < t->rows; r++) {
            if (t->cells[r * 4u + 3u].kind == DNA_MISSING) found_missing = 1;
        }
        CHECK(found_missing, "dna_formula_steps marks untaken branch DNA_MISSING");
        dna_free(t);
    }

    /* dna_formula_reads: R x 1 */
    t = NULL;
    CHECK(dna_formula_reads(f, &t) == DNA_OK && t != NULL && t->rows >= 2u && t->columns == 1u,
          "dna_formula_reads >= 2 areas");
    dna_free(t);

    /* dna_formula_part (F9 with LET wrapping) */
    CHECK(dna_formula_text(f, u"=LET(x, 10, x*3+1)") == DNA_OK, "dna_formula_text LET");
    /* "=LET(x, 10, x*3+1)": "x*3" starts at index 12, length 3 */
    t = NULL;
    CHECK(dna_formula_part(f, 12, 3, &t) == DNA_OK && t != NULL && t->cells[0].as.number == 30.0,
          "dna_formula_part F9 inside LET (x*3 == 30)");
    dna_free(t);

    /* dna_formula_problems on broken syntax */
    CHECK(dna_formula_text(f, u"=SUM(1, (2)") == DNA_OK, "dna_formula_text broken");
    t = NULL;
    CHECK(dna_formula_problems(f, &t) == DNA_OK && t != NULL && t->rows >= 1u && t->columns == 3u,
          "dna_formula_problems reports syntax error");
    dna_free(t);

    /* dna_complete, dna_call_at, dna_highlight */
    t = NULL;
    CHECK(dna_complete(eng, u"=XLO", 4, &t) == DNA_OK && t != NULL && t->rows >= 1u && t->columns == 5u,
          "dna_complete =XLO");
    dna_free(t);

    t = NULL;
    CHECK(dna_call_at(eng, u"=PMT(0.05, 12, ", 15, &t) == DNA_OK && t != NULL &&
          t->rows == 1u && t->columns == 4u && t->cells[3].as.number == 2.0,
          "dna_call_at =PMT active_arg == 2");
    dna_free(t);
    t = NULL;
    CHECK(dna_call_at(eng, u"=1+2", 2, &t) == DNA_OK && t != NULL &&
          t->rows == 0u && t->columns == 4u && t->cells != NULL,
          "dna_call_at outside call == 0 rows non-NULL cells");
    dna_free(t);

    t = NULL;
    CHECK(dna_highlight(eng, u"=SUM(A1, 42)", &t) == DNA_OK && t != NULL &&
          t->rows >= 4u && t->columns == 3u,
          "dna_highlight =SUM(A1, 42)");
    dna_free(t);

    /* dna_define + dna_answer: scalar, cell-ref, omitted answer, legal & illegal re-entrancy */
    double factor = 3.0;
    CHECK(dna_define(eng, u"SCALE", cb_scale, &factor) == DNA_OK, "dna_define SCALE");
    CHECK(dna_define(eng, u"SILENT", cb_silent, NULL) == DNA_OK, "dna_define SILENT");
    dna_answer(NULL, NULL); /* safe no-op */

    CHECK(dna_formula_text(f, u"=SCALE(7)") == DNA_OK, "dna_formula_text =SCALE(7)");
    t = NULL;
    CHECK(dna_formula_value(f, &t) == DNA_OK && t != NULL &&
          t->cells[0].kind == DNA_NUMBER && t->cells[0].as.number == 21.0,
          "L2 UDF scalar =SCALE(7) == 21");
    dna_free(t);

    /* Test L2 UDF with cell reference argument (=SCALE(A1), A1=7) */
    dna_value seven = dna_number(7.0);
    CHECK(dna_formula_set(f, u"A1", &seven, 1) == DNA_OK, "L2 set A1=7 for UDF ref test");
    CHECK(dna_formula_text(f, u"=SCALE(A1)") == DNA_OK, "dna_formula_text =SCALE(A1)");
    t = NULL;
    int32_t ref_udf_st = dna_formula_value(f, &t);
    int ref_udf_ok = (ref_udf_st == DNA_OK && t != NULL &&
                      t->cells[0].kind == DNA_NUMBER && t->cells[0].as.number == 21.0);
    if (!ref_udf_ok) {
        fprintf(stderr, "  [DETAIL] L2 =SCALE(A1) status=%d, kind=%d, int=%lld, num=%.2f, err=",
                ref_udf_st, (t ? (int)t->cells[0].kind : -1),
                (long long)(t ? t->cells[0].as.integer : 0),
                (t && t->cells[0].kind == DNA_NUMBER ? t->cells[0].as.number : 0.0));
        print_u16_err(dna_last_error(eng));
        fputc('\n', stderr);
    }
    CHECK(ref_udf_ok, "L2 UDF cell-ref =SCALE(A1) == 21");
    dna_free(t);

    /* Omitted dna_answer -> #VALUE! (2015) */
    CHECK(dna_formula_text(f, u"=SILENT()") == DNA_OK, "dna_formula_text =SILENT()");
    t = NULL;
    CHECK(dna_formula_value(f, &t) == DNA_OK && t != NULL &&
          t->cells[0].kind == DNA_ERROR && t->cells[0].as.integer == 2015,
          "L2 UDF omitted dna_answer -> #VALUE! (2015)");
    dna_free(t);

    /* Re-entrancy + Guardrail #2 */
    dna_formula *f_sib = NULL;
    CHECK(dna_formula_new(eng, u"=90+9", &f_sib) == DNA_OK && f_sib != NULL, "L2 sibling formula");
    L2UdfState rstate;
    memset(&rstate, 0, sizeof(rstate));
    rstate.eng = eng;
    rstate.active_f = f;
    rstate.sibling_f = f_sib;
    CHECK(dna_define(eng, u"REENTRY", cb_l2_reentry, &rstate) == DNA_OK, "dna_define REENTRY");
    CHECK(dna_formula_text(f, u"=REENTRY()") == DNA_OK, "dna_formula_text =REENTRY()");
    t = NULL;
    CHECK(dna_formula_value(f, &t) == DNA_OK && t != NULL && t->cells[0].as.number == 77.0,
          "L2 REENTRY() returned 77");
    dna_free(t);
    CHECK(rstate.called == 1, "L2 REENTRY callback ran once");
    CHECK(rstate.guardrail2_bad_name_refused, "Guardrail #2: invalid UDF name -> DNA_REFUSED before calculating");
    CHECK(rstate.guardrail2_good_name_bad_arg, "Guardrail #2: valid UDF name while calculating -> DNA_BAD_ARGUMENT");
    CHECK(rstate.illegal_free_ok, "L2 illegal dna_formula_free/dna_engine_free blocked with exact error");
    CHECK(rstate.illegal_text_rejected, "L2 illegal dna_formula_text rejected while calculating");
    CHECK(rstate.legal_call_ok, "L2 legal re-entrant dna_call(SUM) succeeded");
    CHECK(rstate.legal_complete_ok, "L2 legal re-entrant dna_complete succeeded");
    CHECK(rstate.legal_sibling_ok, "L2 legal re-entrant sibling dna_formula_value succeeded");

    dna_formula_free(f_sib);
    dna_formula_free(f);
    dna_formula_free(NULL);
    dna_engine_free(eng);

    /* AMD vs Intel 1-ULP LN in dna_formula_value */
    uint32_t procs[2] = { DNA_PROCESSOR_INTEL, DNA_PROCESSOR_AMD };
    uint64_t expected_bits[2] = { UINT64_C(0x40376deebfb7f46d), UINT64_C(0x40376deebfb7f46e) };
    dna_value ln_in = dna_number(bits_to_f64(UINT64_C(0x420be30a078fed72)));
    for (int i = 0; i < 2; i++) {
        dna_settings s;
        memset(&s, 0, sizeof(s));
        s.size = sizeof(s);
        s.processor = procs[i];
        dna_engine *pe = NULL;
        dna_formula *pf = NULL;
        CHECK(dna_engine_new(&s, &pe) == DNA_OK, "L2 processor engine_new");
        CHECK(dna_formula_new(pe, u"=LN(A1)", &pf) == DNA_OK, "L2 processor formula_new");
        CHECK(dna_formula_set(pf, u"A1", &ln_in, 1) == DNA_OK, "L2 processor set A1");
        t = NULL;
        CHECK(dna_formula_value(pf, &t) == DNA_OK && t != NULL &&
              f64_to_bits(t->cells[0].as.number) == expected_bits[i],
              "L2 dna_formula_value Intel vs AMD 1-ULP LN");
        dna_free(t);
        dna_engine_free(pe);
    }

    CHECK_TRAP_ZERO("after L2 formulas and UDFs");
}

/* =========================================================================
 * LAYER 3 TESTS (20 symbols)
 * ========================================================================= */

typedef struct CloseItCtx {
    dna_engine *eng;
    dna_workbook *book1;
    dna_workbook *book2;
    int called;
    int enter_refused;
    int set_refused;
    int close_err_ok;
    int engine_free_err_ok;
    int sibling_get_ok;
    int call_sum_ok;
} CloseItCtx;

static void DNA_API cb_close_it(void *user, dna_call_context *call, const dna_value *args, uint32_t count) {
    (void)args;
    (void)count;
    CloseItCtx *ctx = (CloseItCtx *)user;
    ctx->called++;

    /* Illegal re-entrancy on calculating workbook & engine */
    int32_t st_efree = dna_engine_free(ctx->eng);
    ctx->engine_free_err_ok = (st_efree == DNA_BAD_ARGUMENT) &&
                              utf16_cstr_eq_ascii(dna_last_error(ctx->eng), "the engine is calculating");

    ctx->enter_refused = (dna_enter(ctx->book1, u"A1", u"A1") == DNA_BAD_ARGUMENT);
    dna_value one = dna_number(1.0);
    ctx->set_refused = (dna_set(ctx->book1, u"A2", &one, 1) == DNA_BAD_ARGUMENT);

    int32_t st_bclose = dna_workbook_close(ctx->book1);
    ctx->close_err_ok = (st_bclose == DNA_BAD_ARGUMENT) &&
                        utf16_cstr_eq_ascii(dna_last_error(ctx->eng), "the workbook is calculating");

    /* Legal re-entrancy on sibling book2 and dna_call */
    const dna_table *t = NULL;
    if (dna_get(ctx->book2, u"A1", &t) == DNA_OK && t != NULL) {
        ctx->sibling_get_ok = (t->cells[0].kind == DNA_NUMBER && t->cells[0].as.number == 123.0);
        dna_free(t);
    }
    dna_value sum_args[2] = { dna_number(4.0), dna_number(6.0) };
    t = NULL;
    if (dna_call(ctx->eng, u"SUM", sum_args, 2, &t) == DNA_OK && t != NULL) {
        ctx->call_sum_ok = (t->cells[0].kind == DNA_NUMBER && t->cells[0].as.number == 10.0);
        dna_free(t);
    }

    dna_value ans = dna_number(555.0);
    dna_answer(call, &ans);
}

static int32_t DNA_API dummy_reader(void *user, const dna_char *path, void *sink) {
    (void)user;
    (void)path;
    (void)sink;
    return 0;
}

static void test_layer3_workbooks_policy_deferred(void) {
    dna_engine *eng = NULL;
    dna_settings s;
    memset(&s, 0, sizeof(s));
    s.size = sizeof(s);
    s.seed = 42;
    CHECK(dna_engine_new(&s, &eng) == DNA_OK && eng != NULL, "L3 engine_new");

    /* Policy-gated config BEFORE first workbook: dna_allow_macros & dna_read_files_with */
    CHECK(dna_allow_macros(NULL, DNA_MACROS_OFF) == DNA_BAD_ARGUMENT, "dna_allow_macros NULL engine");
    CHECK(dna_allow_macros(eng, DNA_MACROS_OFF) == DNA_OK, "dna_allow_macros(OFF) == DNA_OK");
    CHECK(dna_allow_macros(eng, DNA_MACROS_GUARDED) == DNA_NOT_MODELLED &&
          dna_length(dna_last_error(eng)) > 0, "dna_allow_macros(GUARDED) == DNA_NOT_MODELLED");
    CHECK(dna_allow_macros(eng, DNA_MACROS_UNGUARDED) == DNA_NOT_MODELLED &&
          dna_length(dna_last_error(eng)) > 0, "dna_allow_macros(UNGUARDED) == DNA_NOT_MODELLED");
    CHECK(dna_allow_macros(eng, 99u) == DNA_BAD_ARGUMENT, "dna_allow_macros(>2) == DNA_BAD_ARGUMENT");

    CHECK(dna_read_files_with(NULL, NULL, NULL) == DNA_BAD_ARGUMENT, "dna_read_files_with NULL engine");
    CHECK(dna_read_files_with(eng, NULL, NULL) == DNA_OK, "dna_read_files_with(NULL) == DNA_OK");
    CHECK(dna_read_files_with(eng, dummy_reader, NULL) == DNA_NOT_MODELLED &&
          dna_length(dna_last_error(eng)) > 0, "dna_read_files_with(cb) == DNA_NOT_MODELLED");

    /* dna_give_file safe void no-op */
    const unsigned char dummy_bytes[4] = { 1, 2, 3, 4 };
    dna_give_file(NULL, NULL, 0);
    dna_give_file((void *)dummy_bytes, dummy_bytes, sizeof(dummy_bytes));

    /* Create workbook & test Guardrail #6 (before_books checked BEFORE level > 2) */
    dna_workbook *book = NULL;
    CHECK(dna_workbook_new(eng, NULL) == DNA_BAD_ARGUMENT, "dna_workbook_new NULL out");
    CHECK(dna_workbook_new(eng, &book) == DNA_OK && book != NULL, "dna_workbook_new");

    CHECK(dna_allow_macros(eng, 99u) == DNA_BAD_ARGUMENT &&
          utf16_cstr_eq_ascii(dna_last_error(eng), "this comes before the engine's first workbook"),
          "Guardrail #6: dna_allow_macros after book checks before_books BEFORE level > 2");
    CHECK(dna_read_files_with(eng, NULL, NULL) == DNA_BAD_ARGUMENT &&
          utf16_cstr_eq_ascii(dna_last_error(eng), "this comes before the engine's first workbook"),
          "dna_read_files_with after book -> before_books error");

    /* dna_set preserves -0.0 bit-exact (B1-6) */
    dna_value neg0 = dna_number(bits_to_f64(UINT64_C(0x8000000000000000)));
    CHECK(dna_set(book, u"A1", &neg0, 1) == DNA_OK, "L3 dna_set -0.0");
    const dna_table *t = NULL;
    CHECK(dna_get(book, u"A1", &t) == DNA_OK && t != NULL, "L3 dna_get A1");
    if (t != NULL) {
        CHECK(t->cells[0].kind == DNA_NUMBER &&
              t->cells[0].state == DNA_ENTERED &&
              f64_to_bits(t->cells[0].as.number) == UINT64_C(0x8000000000000000),
              "L3 dna_set preserves -0.0 bit-exact & state==DNA_ENTERED");
        dna_free(t);
    }

    /* Cell provenance states: ENTERED (0), CALCULATED (1), UNSUPPORTED (4) + dna_why */
    CHECK(dna_enter(book, u"B1", u"10") == DNA_OK, "dna_enter B1=10");
    CHECK(dna_enter(book, u"B2", u"=B1*2") == DNA_OK, "dna_enter B2==B1*2");
    CHECK(dna_enter(book, u"B3", u"=CELL(\"filename\", B1)") == DNA_OK, "dna_enter B3=CELL(filename)");
    t = NULL;
    CHECK(dna_get(book, u"B1:B4", &t) == DNA_OK && t != NULL && t->rows == 4u && t->columns == 1u,
          "dna_get B1:B4");
    if (t != NULL) {
        CHECK(t->cells[0].kind == DNA_NUMBER && t->cells[0].state == DNA_ENTERED && t->cells[0].as.number == 10.0,
              "B1 ENTERED 10");
        CHECK(t->cells[1].kind == DNA_NUMBER && t->cells[1].state == DNA_CALCULATED && t->cells[1].as.number == 20.0,
              "B2 CALCULATED 20");
        CHECK(t->cells[2].kind == DNA_EMPTY && t->cells[2].state == DNA_UNSUPPORTED,
              "B3 CELL(filename) -> (DNA_EMPTY, DNA_UNSUPPORTED)");
        CHECK(t->cells[3].kind == DNA_EMPTY && t->cells[3].state == DNA_ENTERED,
              "B4 empty -> (DNA_EMPTY, DNA_ENTERED)");
        dna_free(t);
    }
    t = NULL;
    CHECK(dna_why(book, u"B1:B3", &t) == DNA_OK && t != NULL && t->rows == 3u, "dna_why B1:B3");
    if (t != NULL) {
        CHECK(t->cells[0].kind == DNA_EMPTY && t->cells[0].state == DNA_ENTERED, "dna_why B1 empty");
        CHECK(t->cells[1].kind == DNA_EMPTY && t->cells[1].state == DNA_ENTERED, "dna_why B2 empty");
        CHECK(t->cells[2].kind == DNA_TEXT && t->cells[2].length > 0u, "dna_why B3 non-empty refusal text");
        dna_free(t);
    }
    CHECK(dna_get(book, u"A1:Z1000000", &t) == DNA_BAD_ARGUMENT, "dna_get >16M cell cap -> DNA_BAD_ARGUMENT");
    CHECK(dna_why(book, u"A1:Z1000000", &t) == DNA_BAD_ARGUMENT, "dna_why >16M cell cap -> DNA_BAD_ARGUMENT");

    /* Dynamic spills =SEQUENCE(3,2) and #SPILL! (2045) */
    CHECK(dna_enter(book, u"D1", u"=SEQUENCE(3,2)") == DNA_OK, "dna_enter D1==SEQUENCE(3,2)");
    t = NULL;
    CHECK(dna_get(book, u"D1:E3", &t) == DNA_OK && t != NULL && t->rows == 3u && t->columns == 2u,
          "dna_get spill D1:E3");
    if (t != NULL) {
        int spill_ok = 1;
        for (uint32_t i = 0; i < 6u; i++) {
            if (t->cells[i].kind != DNA_NUMBER || t->cells[i].state != DNA_CALCULATED ||
                t->cells[i].as.number != (double)(i + 1u)) {
                spill_ok = 0;
            }
        }
        CHECK(spill_ok, "SEQUENCE(3,2) spills 1..6 with DNA_CALCULATED");
        dna_free(t);
    }
    /* Block spill at E2 -> D1 becomes #SPILL! (2045) */
    CHECK(dna_enter(book, u"E2", u"999") == DNA_OK, "block spill at E2");
    t = NULL;
    CHECK(dna_get(book, u"D1", &t) == DNA_OK && t != NULL &&
          t->cells[0].kind == DNA_ERROR && t->cells[0].as.integer == 2045,
          "blocked SEQUENCE(3,2) yields #SPILL! (2045)");
    dna_free(t);
    /* Clear blocker E2 -> spill recovers */
    CHECK(dna_enter(book, u"E2", u"") == DNA_OK, "clear blocker E2");
    t = NULL;
    CHECK(dna_get(book, u"E3", &t) == DNA_OK && t != NULL &&
          t->cells[0].kind == DNA_NUMBER && t->cells[0].as.number == 6.0,
          "unblocked spill recovers E3 == 6");
    dna_free(t);

    /* Circular reference & dna_calculate (dirty=0 vs force-all=1) */
    CHECK(dna_enter(book, u"G1", u"=G2+1") == DNA_OK, "enter circular G1==G2+1");
    CHECK(dna_enter(book, u"G2", u"=G1+1") == DNA_OK, "enter circular G2==G1+1");
    CHECK(dna_calculate(book, 0) == DNA_OK, "dna_calculate(book, 0) dirty");
    t = NULL;
    CHECK(dna_get(book, u"G1", &t) == DNA_OK && t != NULL &&
          t->cells[0].kind == DNA_NUMBER && t->cells[0].as.number == 0.0,
          "non-iterative circular cell settles to 0.0");
    dna_free(t);

    CHECK(dna_enter(book, u"H1", u"=RAND()") == DNA_OK, "enter H1==RAND()");
    t = NULL;
    CHECK(dna_get(book, u"H1", &t) == DNA_OK && t != NULL && t->cells[0].kind == DNA_NUMBER, "get H1 RAND #1");
    double r1 = (t != NULL) ? t->cells[0].as.number : -1.0;
    dna_free(t);
    CHECK(dna_calculate(book, 1) == DNA_OK, "dna_calculate(book, 1) force-all");
    t = NULL;
    CHECK(dna_get(book, u"H1", &t) == DNA_OK && t != NULL && t->cells[0].kind == DNA_NUMBER, "get H1 RAND #2");
    double r2 = (t != NULL) ? t->cells[0].as.number : -1.0;
    dna_free(t);
    CHECK(r1 >= 0.0 && r1 < 1.0 && r2 >= 0.0 && r2 < 1.0 && r1 != r2,
          "dna_calculate force-all advances volatile RAND()");

    /* dna_workbook_formula: formula cell vs constant cell */
    t = NULL;
    CHECK(dna_workbook_formula(book, u"B2", &t) == DNA_OK && t != NULL &&
          t->cells[0].kind == DNA_TEXT && utf16_eq_ascii(t->cells[0].as.text, t->cells[0].length, "=B1*2"),
          "dna_workbook_formula(B2) == '=B1*2'");
    dna_free(t);
    CHECK(dna_workbook_formula(book, u"B1", &t) == DNA_BAD_ARGUMENT,
          "dna_workbook_formula on constant cell -> DNA_BAD_ARGUMENT");

    /* Campaign 2 deferred symbols: validation + DNA_NOT_MODELLED + non-empty dna_last_error */
    dna_workbook *tmp_book = NULL;
    CHECK(dna_workbook_open(eng, NULL, &tmp_book) == DNA_BAD_ARGUMENT, "dna_workbook_open NULL path");
    CHECK(dna_workbook_open(eng, u"missing.xlsx", &tmp_book) == DNA_NOT_MODELLED &&
          dna_length(dna_last_error(eng)) > 0, "dna_workbook_open -> DNA_NOT_MODELLED");

    CHECK(dna_workbook_open_bytes(eng, u"x.xlsx", NULL, 4, &tmp_book) == DNA_BAD_ARGUMENT,
          "dna_workbook_open_bytes NULL bytes");
    CHECK(dna_workbook_open_bytes(eng, u"x.xlsx", dummy_bytes, sizeof(dummy_bytes), &tmp_book) == DNA_NOT_MODELLED &&
          dna_length(dna_last_error(eng)) > 0, "dna_workbook_open_bytes -> DNA_NOT_MODELLED");

    CHECK(dna_workbook_save(book, NULL) == DNA_BAD_ARGUMENT, "dna_workbook_save NULL path");
    CHECK(dna_workbook_save(book, u"out.xlsx") == DNA_NOT_MODELLED &&
          dna_length(dna_last_error(eng)) > 0, "dna_workbook_save -> DNA_NOT_MODELLED");

    const uint8_t *out_bytes = NULL;
    size_t out_len = 0;
    CHECK(dna_workbook_save_bytes(book, NULL, &out_len) == DNA_BAD_ARGUMENT,
          "dna_workbook_save_bytes NULL bytes");
    CHECK(dna_workbook_save_bytes(book, &out_bytes, &out_len) == DNA_NOT_MODELLED &&
          dna_length(dna_last_error(eng)) > 0, "dna_workbook_save_bytes -> DNA_NOT_MODELLED");

    CHECK(dna_member(book, 0, u"Name", 99, NULL, 0, &t) == DNA_BAD_ARGUMENT,
          "dna_member invalid how=99 -> DNA_BAD_ARGUMENT");
    CHECK(dna_member(book, 0, u"Name", DNA_GET, NULL, 0, &t) == DNA_NOT_MODELLED &&
          dna_length(dna_last_error(eng)) > 0, "dna_member -> DNA_NOT_MODELLED");

    CHECK(dna_class(book, 0, NULL) == DNA_BAD_ARGUMENT, "dna_class NULL answer");
    CHECK(dna_class(book, 0, &t) == DNA_NOT_MODELLED &&
          dna_length(dna_last_error(eng)) > 0, "dna_class -> DNA_NOT_MODELLED");

    dna_release(NULL, 0);
    dna_release(book, 1);

    CHECK(dna_workbook_close(book) == DNA_OK, "dna_workbook_close(book) == DNA_OK");
    CHECK(dna_workbook_close(NULL) == DNA_OK, "dna_workbook_close(NULL) == DNA_OK");
    CHECK(dna_engine_free(eng) == DNA_OK, "dna_engine_free(eng) == DNA_OK");

    /* Guardrail #4: AMD vs Intel 1-ULP LN in dna_get, dna_workbook_steps, AND dna_workbook_part */
    uint32_t procs[2] = { DNA_PROCESSOR_INTEL, DNA_PROCESSOR_AMD };
    uint64_t expected_bits[2] = { UINT64_C(0x40376deebfb7f46d), UINT64_C(0x40376deebfb7f46e) };
    dna_value ln_in = dna_number(bits_to_f64(UINT64_C(0x420be30a078fed72)));
    for (int i = 0; i < 2; i++) {
        dna_settings ps;
        memset(&ps, 0, sizeof(ps));
        ps.size = sizeof(ps);
        ps.processor = procs[i];
        dna_engine *pe = NULL;
        dna_workbook *pb = NULL;
        CHECK(dna_engine_new(&ps, &pe) == DNA_OK, "L3 processor engine_new");
        CHECK(dna_workbook_new(pe, &pb) == DNA_OK, "L3 processor workbook_new");
        CHECK(dna_set(pb, u"A1", &ln_in, 1) == DNA_OK, "L3 processor set A1");
        CHECK(dna_enter(pb, u"B1", u"=LN(A1)") == DNA_OK, "L3 processor enter B1==LN(A1)");

        t = NULL;
        CHECK(dna_get(pb, u"B1", &t) == DNA_OK && t != NULL &&
              f64_to_bits(t->cells[0].as.number) == expected_bits[i],
              "L3 dna_get Intel vs AMD 1-ULP LN");
        dna_free(t);

        t = NULL;
        CHECK(dna_workbook_steps(pb, u"B1", &t) == DNA_OK && t != NULL && t->rows >= 2u && t->columns == 4u,
              "L3 dna_workbook_steps =LN(A1)");
        if (t != NULL) {
            uint64_t last_bits = f64_to_bits(t->cells[(t->rows - 1u) * 4u + 3u].as.number);
            CHECK(last_bits == expected_bits[i], "L3 dna_workbook_steps Intel vs AMD 1-ULP LN (Guardrail #4)");
            dna_free(t);
        }

        /* "=LN(A1)": "LN(A1)" starts at 1, length 6 */
        t = NULL;
        CHECK(dna_workbook_part(pb, u"B1", 1, 6, &t) == DNA_OK && t != NULL &&
              f64_to_bits(t->cells[0].as.number) == expected_bits[i],
              "L3 dna_workbook_part Intel vs AMD 1-ULP LN (Guardrail #4)");
        dna_free(t);

        dna_engine_free(pe);
    }

    /* CLOSEIT() callback re-entrancy + UDF workbook_steps -> DNA_NOT_MODELLED */
    dna_engine *ce = NULL;
    dna_workbook *b1 = NULL;
    dna_workbook *b2 = NULL;
    CloseItCtx ctx;
    memset(&ctx, 0, sizeof(ctx));
    CHECK(dna_engine_new(NULL, &ce) == DNA_OK, "CLOSEIT engine_new");
    CHECK(dna_define(ce, u"CLOSEIT", cb_close_it, &ctx) == DNA_OK, "dna_define CLOSEIT");
    CHECK(dna_workbook_new(ce, &b1) == DNA_OK, "CLOSEIT book1");
    CHECK(dna_workbook_new(ce, &b2) == DNA_OK, "CLOSEIT book2");
    ctx.eng = ce;
    ctx.book1 = b1;
    ctx.book2 = b2;
    CHECK(dna_enter(b2, u"A1", u"123") == DNA_OK, "CLOSEIT book2 A1=123");
    CHECK(dna_enter(b1, u"A1", u"=CLOSEIT()") == DNA_OK, "CLOSEIT book1 A1==CLOSEIT()");

    t = NULL;
    CHECK(dna_get(b1, u"A1", &t) == DNA_OK && t != NULL && t->cells[0].as.number == 555.0,
          "CLOSEIT dna_get(book1, A1) == 555");
    dna_free(t);
    CHECK(ctx.called == 1, "CLOSEIT callback ran once");
    CHECK(ctx.engine_free_err_ok, "CLOSEIT dna_engine_free blocked ('the engine is calculating')");
    CHECK(ctx.enter_refused, "CLOSEIT dna_enter(book1) refused");
    CHECK(ctx.set_refused, "CLOSEIT dna_set(book1) refused");
    CHECK(ctx.close_err_ok, "CLOSEIT dna_workbook_close(book1) blocked ('the workbook is calculating')");
    CHECK(ctx.sibling_get_ok, "CLOSEIT legal sibling dna_get(book2) == 123");
    CHECK(ctx.call_sum_ok, "CLOSEIT legal dna_call(SUM) == 10");

    /* UDF cell steps refused with DNA_NOT_MODELLED */
    CHECK(dna_workbook_steps(b1, u"A1", &t) == DNA_NOT_MODELLED, "dna_workbook_steps on UDF -> DNA_NOT_MODELLED");

    /* After calculation ends, closing book1 succeeds and book2 remains usable. */
    dna_workbook_close(b1);
    t = NULL;
    CHECK(dna_get(b2, u"A1", &t) == DNA_OK && t != NULL && t->cells[0].as.number == 123.0,
          "book2 still usable after closing book1");
    dna_free(t);

    dna_engine_free(ce);
    CHECK_TRAP_ZERO("after L3 workbooks/policy/deferred/CLOSEIT");
}

/* =========================================================================
 * ITERATION 2 REGRESSION SUITES (Non-ASCII Errors, L3 Multi-Area UDF,
 * 7-Thread Pthread Contention Hammer & 200-Trial Owner Free Under Load)
 * ========================================================================= */

static void DNA_API cb_count_args(void *user, dna_call_context *call,
                                  const dna_value *args, uint32_t count) {
    int *invocations = (int *)user;
    if (invocations != NULL) {
        (*invocations)++;
    }
    double out_num = (double)count;
    if (count == 1u && args != NULL && args[0].kind == DNA_ERROR) {
        out_num = (double)args[0].as.integer + 0.5;
    }
    dna_value ans = dna_number(out_num);
    dna_answer(call, &ans);
}

static void test_non_ascii_error_strings_no_trap(void) {
    dna_engine *eng = NULL;
    dna_workbook *book = NULL;
    CHECK(dna_engine_new(NULL, &eng) == DNA_OK && eng != NULL, "non-ASCII engine_new");
    CHECK(dna_workbook_new(eng, &book) == DNA_OK && book != NULL, "non-ASCII workbook_new");

#if defined(__x86_64__) && (defined(__GNUC__) || defined(__clang__))
    uint16_t orig_cw = 0;
    uint32_t orig_mxcsr = 0;
    __asm__ volatile("fnstcw %0" : "=m"(orig_cw));
    __asm__ volatile("stmxcsr %0" : "=m"(orig_mxcsr));
    uint16_t hostile_cw = 0x0340u;
    uint32_t hostile_mxcsr = 0x9FC0u;
    __asm__ volatile("fnclex; fldcw %0; ldmxcsr %1" : : "m"(hostile_cw), "m"(hostile_mxcsr));
#endif

    const dna_table *t = NULL;
    int32_t st_call = dna_call(eng, u"caf\u00e9", NULL, 0, &t);
    uint32_t trap_call = dnacalc_rt_last_trap_code();
    char err_call[256];
    memset(err_call, 0, sizeof(err_call));
    const dna_char *e1 = dna_last_error(eng);
    (void)dna_to_utf8(e1, dna_length(e1), err_call, sizeof(err_call), NULL);

    int32_t st_param = dna_parameters(eng, u"\U0001F600", &t);
    uint32_t trap_param = dnacalc_rt_last_trap_code();
    char err_param[256];
    memset(err_param, 0, sizeof(err_param));
    const dna_char *e2 = dna_last_error(eng);
    (void)dna_to_utf8(e2, dna_length(e2), err_param, sizeof(err_param), NULL);

    int32_t st_get = dna_get(book, u"\u00e9!A1", &t);
    uint32_t trap_get = dnacalc_rt_last_trap_code();

    int32_t st_enter_bad_addr = dna_enter(book, u"\u00e9!A1", u"\u20ac123");
    uint32_t trap_bad_addr = dnacalc_rt_last_trap_code();

    int32_t st_enter_euro = dna_enter(book, u"A1", u"\u20ac123");
    uint32_t trap_euro = dnacalc_rt_last_trap_code();

    int32_t st_enter_half = dna_enter(book, u"A1", u"\u00bd");
    uint32_t trap_half = dnacalc_rt_last_trap_code();

#if defined(__x86_64__) && (defined(__GNUC__) || defined(__clang__))
    uint16_t after_cw = 0;
    uint32_t after_mxcsr = 0;
    __asm__ volatile("fnstcw %0" : "=m"(after_cw));
    __asm__ volatile("stmxcsr %0" : "=m"(after_mxcsr));
    __asm__ volatile("fnclex; fldcw %0; ldmxcsr %1" : : "m"(orig_cw), "m"(orig_mxcsr));
    CHECK(after_cw == hostile_cw, "non-ASCII errors preserve caller x87 CW");
    CHECK((after_mxcsr & ~0x3Fu) == hostile_mxcsr, "non-ASCII errors preserve caller MXCSR");
#endif

    CHECK(st_call == DNA_BAD_ARGUMENT && trap_call == 0u, "dna_call(u\"café\") returns DNA_BAD_ARGUMENT, trap=0");
    CHECK(strcmp(err_call, "there is no worksheet function \"caf\xC3\xA9\"") == 0,
          "dna_call(u\"café\") preserves exact UTF-8 in dna_last_error");
    CHECK(st_param == DNA_BAD_ARGUMENT && trap_param == 0u, "dna_parameters(u\"😀\") returns DNA_BAD_ARGUMENT, trap=0");
    CHECK(strcmp(err_param, "there is no worksheet function \"\xF0\x9F\x98\x80\"") == 0,
          "dna_parameters(u\"😀\") preserves exact UTF-8 in dna_last_error");
    CHECK(st_get == DNA_BAD_ARGUMENT && trap_get == 0u, "dna_get(u\"é!A1\") returns DNA_BAD_ARGUMENT, trap=0");
    CHECK(st_enter_bad_addr == DNA_BAD_ARGUMENT && trap_bad_addr == 0u,
          "dna_enter(u\"é!A1\", u\"€123\") returns DNA_BAD_ARGUMENT, trap=0");
    CHECK(st_enter_euro == DNA_OK && trap_euro == 0u, "dna_enter(u\"A1\", u\"€123\") succeeds as text, trap=0");
    CHECK(st_enter_half == DNA_REFUSED && trap_half == 0u,
          "dna_enter(u\"A1\", u\"½\") returns DNA_REFUSED, trap=0");

    /* Engine and workbook MUST remain completely usable afterward! */
    int dummy_inv = 0;
    CHECK(dna_define(eng, u"AFTER_UTF8", cb_count_args, &dummy_inv) == DNA_OK,
          "engine usable for dna_define after non-ASCII errors");
    CHECK(dna_enter(book, u"C1", u"99") == DNA_OK, "workbook usable for dna_enter after non-ASCII errors");
    t = NULL;
    CHECK(dna_get(book, u"C1", &t) == DNA_OK && t != NULL && t->cells[0].as.number == 99.0,
          "workbook usable for dna_get after non-ASCII errors");
    dna_free(t);
    t = NULL;
    CHECK(dna_why(book, u"C1", &t) == DNA_OK && t != NULL,
          "workbook usable for dna_why after non-ASCII errors");
    dna_free(t);

    dna_workbook_close(book);
    dna_engine_free(eng);
    CHECK_TRAP_ZERO("after non-ASCII error strings regression test");
}

static void test_layer3_multi_area_udf(void) {
    dna_engine *eng = NULL;
    dna_formula *fml = NULL;
    dna_workbook *book = NULL;
    int invocations = 0;

    CHECK(dna_engine_new(NULL, &eng) == DNA_OK && eng != NULL, "multi-area UDF engine_new");
    CHECK(dna_define(eng, u"COUNT_ARGS", cb_count_args, &invocations) == DNA_OK,
          "multi-area UDF dna_define COUNT_ARGS");

    /* Layer 2 parity check */
    CHECK(dna_formula_new(eng, u"=COUNT_ARGS((B1, B2))", &fml) == DNA_OK && fml != NULL,
          "L2 multi-area formula_new");
    dna_value ten = dna_number(10.0);
    dna_value twenty = dna_number(20.0);
    CHECK(dna_formula_set(fml, u"B1", &ten, 1) == DNA_OK, "L2 multi-area set B1");
    CHECK(dna_formula_set(fml, u"B2", &twenty, 1) == DNA_OK, "L2 multi-area set B2");
    const dna_table *t = NULL;
    CHECK(dna_formula_value(fml, &t) == DNA_OK && t != NULL &&
          t->cells[0].kind == DNA_NUMBER && t->cells[0].as.number == 2015.5,
          "L2 COUNT_ARGS((B1, B2)) receives DNA_ERROR(2015) -> 2015.5");
    dna_free(t);

    /* Layer 3 parity check */
    CHECK(dna_workbook_new(eng, &book) == DNA_OK && book != NULL, "L3 multi-area workbook_new");
    CHECK(dna_enter(book, u"B1", u"10") == DNA_OK, "L3 multi-area enter B1");
    CHECK(dna_enter(book, u"B2", u"20") == DNA_OK, "L3 multi-area enter B2");
    CHECK(dna_enter(book, u"A1", u"=COUNT_ARGS((B1, B2))") == DNA_OK,
          "L3 multi-area enter A1==COUNT_ARGS((B1, B2))");
    t = NULL;
    CHECK(dna_get(book, u"A1", &t) == DNA_OK && t != NULL &&
          t->cells[0].kind == DNA_NUMBER && t->cells[0].state == DNA_CALCULATED &&
          t->cells[0].as.number == 2015.5,
          "L3 COUNT_ARGS((B1, B2)) receives DNA_ERROR(2015) -> 2015.5");
    dna_free(t);
    CHECK(invocations == 2, "COUNT_ARGS callback invoked in both L2 and L3");

    dna_workbook_close(book);
    dna_formula_free(fml);
    dna_engine_free(eng);
    CHECK_TRAP_ZERO("after L3 multi-area UDF test");
}

typedef struct HammerShared {
    dna_engine *eng;
    dna_formula *fml;
    dna_workbook *book;
    _Atomic int stop;
    _Atomic int foreign_bad;
    _Atomic int foreign_err_wrong;
    _Atomic uint32_t foreign_trap;
} HammerShared;

typedef struct HammerWorkerArgs {
    HammerShared *shared;
    int role;
} HammerWorkerArgs;

static void *hammer_foreign_worker(void *raw) {
    HammerWorkerArgs *w = (HammerWorkerArgs *)raw;
    HammerShared *s = w->shared;
    dna_value one = dna_number(-5.0);
    while (!atomic_load_explicit(&s->stop, memory_order_acquire)) {
        const dna_table *t = NULL;
        switch (w->role) {
            case 0: {
                int32_t st = dna_call(s->eng, u"ABS", &one, 1, &t);
                if (st != DNA_WRONG_THREAD) {
                    atomic_fetch_add_explicit(&s->foreign_bad, 1, memory_order_relaxed);
                }
                if (t != NULL) dna_free(t);
                break;
            }
            case 1: {
                int32_t st = dna_formula_value(s->fml, &t);
                if (st != DNA_WRONG_THREAD) {
                    atomic_fetch_add_explicit(&s->foreign_bad, 1, memory_order_relaxed);
                }
                if (t != NULL) dna_free(t);
                break;
            }
            case 2: {
                int32_t st = dna_get(s->book, u"A1", &t);
                if (st != DNA_WRONG_THREAD) {
                    atomic_fetch_add_explicit(&s->foreign_bad, 1, memory_order_relaxed);
                }
                if (t != NULL) dna_free(t);
                break;
            }
            case 3: {
                const dna_char *why = dna_last_error(s->eng);
                if (!utf16_cstr_eq_ascii(why, "the engine belongs to other thread")) {
                    atomic_fetch_add_explicit(&s->foreign_err_wrong, 1, memory_order_relaxed);
                }
                break;
            }
            case 4:
                if (dna_engine_free(s->eng) != DNA_WRONG_THREAD) {
                    atomic_fetch_add_explicit(&s->foreign_bad, 1, memory_order_relaxed);
                }
                break;
            case 5:
                dna_formula_free(s->fml);
                break;
            default:
                if (dna_workbook_close(s->book) != DNA_WRONG_THREAD) {
                    atomic_fetch_add_explicit(&s->foreign_bad, 1, memory_order_relaxed);
                }
                break;
        }
    }
    uint32_t tr = dnacalc_rt_last_trap_code();
    if (tr != 0u) {
        atomic_store_explicit(&s->foreign_trap, tr, memory_order_release);
    }
    return NULL;
}

typedef struct FreeRaceShared {
    _Atomic uintptr_t eng_raw;
    _Atomic int stop;
    _Atomic uint32_t reader_trap;
} FreeRaceShared;

static void *free_race_reader_worker(void *raw) {
    FreeRaceShared *s = (FreeRaceShared *)raw;
    while (!atomic_load_explicit(&s->stop, memory_order_acquire)) {
        uintptr_t p = atomic_load_explicit(&s->eng_raw, memory_order_acquire);
        if (p != 0u) {
            const dna_engine *e = (const dna_engine *)p;
            (void)dna_last_error(e);
            (void)dna_processor(e);
        }
    }
    uint32_t tr = dnacalc_rt_last_trap_code();
    if (tr != 0u) {
        atomic_store_explicit(&s->reader_trap, tr, memory_order_release);
    }
    return NULL;
}

static void test_pthread_contention_and_free_under_load(void) {
    /* Part A: 7 foreign hammer threads vs owner thread (2000 owner iters x 3 calls) */
    dna_engine *eng = NULL;
    dna_formula *fml = NULL;
    dna_workbook *book = NULL;
    CHECK(dna_engine_new(NULL, &eng) == DNA_OK && eng != NULL, "hammer engine_new");
    CHECK(dna_formula_new(eng, u"=1+2", &fml) == DNA_OK && fml != NULL, "hammer formula_new");
    CHECK(dna_workbook_new(eng, &book) == DNA_OK && book != NULL, "hammer workbook_new");
    CHECK(dna_enter(book, u"A1", u"42") == DNA_OK, "hammer enter A1=42");

    HammerShared hs;
    hs.eng = eng;
    hs.fml = fml;
    hs.book = book;
    atomic_init(&hs.stop, 0);
    atomic_init(&hs.foreign_bad, 0);
    atomic_init(&hs.foreign_err_wrong, 0);
    atomic_init(&hs.foreign_trap, 0u);

    pthread_t ths[7];
    HammerWorkerArgs wargs[7];
    for (int i = 0; i < 7; i++) {
        wargs[i].shared = &hs;
        wargs[i].role = i;
        CHECK(pthread_create(&ths[i], NULL, hammer_foreign_worker, &wargs[i]) == 0,
              "hammer pthread_create");
    }

    int owner_bad = 0;
    dna_value neg7 = dna_number(-7.0);
    for (int iter = 0; iter < 2000; iter++) {
        const dna_table *t = NULL;
        if (dna_call(eng, u"ABS", &neg7, 1, &t) != DNA_OK || t == NULL || t->cells[0].as.number != 7.0) {
            owner_bad++;
        }
        dna_free(t);

        t = NULL;
        if (dna_formula_value(fml, &t) != DNA_OK || t == NULL || t->cells[0].as.number != 3.0) {
            owner_bad++;
        }
        dna_free(t);

        t = NULL;
        if (dna_get(book, u"A1", &t) != DNA_OK || t == NULL || t->cells[0].as.number != 42.0) {
            owner_bad++;
        }
        dna_free(t);
    }

    atomic_store_explicit(&hs.stop, 1, memory_order_release);
    for (int i = 0; i < 7; i++) {
        pthread_join(ths[i], NULL);
    }

    int f_bad = atomic_load_explicit(&hs.foreign_bad, memory_order_acquire);
    int f_err = atomic_load_explicit(&hs.foreign_err_wrong, memory_order_acquire);
    uint32_t f_trap = atomic_load_explicit(&hs.foreign_trap, memory_order_acquire);
    CHECK(owner_bad == 0, "7-thread hammer: owner_bad == 0");
    CHECK(f_bad == 0, "7-thread hammer: foreign_bad == 0 (all DNA_WRONG_THREAD)");
    CHECK(f_err == 0, "7-thread hammer: foreign_err_wrong == 0 ('the engine belongs to other thread')");
    CHECK(f_trap == 0u, "7-thread hammer: foreign_trap == 0");

    dna_workbook_close(book);
    dna_formula_free(fml);
    dna_engine_free(eng);

    /* Part B: 200-trial owner dna_engine_free under 6 foreign reader threads */
    FreeRaceShared frs;
    atomic_init(&frs.eng_raw, (uintptr_t)0u);
    atomic_init(&frs.stop, 0);
    atomic_init(&frs.reader_trap, 0u);

    pthread_t rths[6];
    for (int i = 0; i < 6; i++) {
        CHECK(pthread_create(&rths[i], NULL, free_race_reader_worker, &frs) == 0,
              "free-race pthread_create");
    }

    int leaked_engines = 0;
    for (int trial = 0; trial < 200; trial++) {
        dna_engine *te = NULL;
        if (dna_engine_new(NULL, &te) != DNA_OK || te == NULL) {
            leaked_engines++;
            continue;
        }
        atomic_store_explicit(&frs.eng_raw, (uintptr_t)te, memory_order_release);
        for (volatile int spin = 0; spin < 200; spin++) {
        }
        dna_engine_free(te);
        atomic_store_explicit(&frs.eng_raw, (uintptr_t)0u, memory_order_release);
        for (volatile int spin = 0; spin < 50; spin++) {
        }
        if (dna_processor(te) != 0u) {
            leaked_engines++;
        }
    }

    atomic_store_explicit(&frs.stop, 1, memory_order_release);
    for (int i = 0; i < 6; i++) {
        pthread_join(rths[i], NULL);
    }

    CHECK(leaked_engines == 0, "200-trial owner dna_engine_free under 6 foreign readers: leaked_engines == 0");
    CHECK(atomic_load_explicit(&frs.reader_trap, memory_order_acquire) == 0u,
          "200-trial owner free race: reader_trap == 0");
    CHECK_TRAP_ZERO("after pthread contention & owner free-under-load tests");
}

/* =========================================================================
 * WORK AREA 1 SYNC (a9b172f4) FFI1-FFI13 END-TO-END REGRESSION SUITE
 * ========================================================================= */

typedef struct ConvertProbe {
    int num_ok;
    int text_ok;
    int date_ok;
    int bool_ok;
    int empty_ok;
    int err_refused;
    int arr_refused;
    int bad_kind;
    int null_bad;
} ConvertProbe;

static void DNA_API cb_convert_probe(void *user, dna_call_context *call,
                                     const dna_value *args, uint32_t count) {
    ConvertProbe *p = (ConvertProbe *)user;
    if (count < 5u) return;
    dna_value out;

    /* 1. Text "1.200,50" in de-DE -> DNA_NUMBER 1200.5 */
    memset(&out, 0, sizeof(out));
    if (dna_convert(call, &args[0], DNA_NUMBER, &out) == DNA_OK &&
        out.kind == DNA_NUMBER && out.as.number == 1200.5) {
        p->num_ok = 1;
    }

    /* 2. Number 42.5 -> DNA_TEXT "42,5" (de-DE) / "42.5" (en-US); kept alive until return */
    memset(&out, 0, sizeof(out));
    if (dna_convert(call, &args[1], DNA_TEXT, &out) == DNA_OK &&
        out.kind == DNA_TEXT && out.as.text != NULL && out.length >= 3u) {
        p->text_ok = 1;
    }

    /* 3. Serial number -> DNA_DATE (applies 1904 or 1900 leap-year adjustment) */
    memset(&out, 0, sizeof(out));
    if (dna_convert(call, &args[2], DNA_DATE, &out) == DNA_OK &&
        out.kind == DNA_DATE && out.as.number == 46060.5) {
        p->date_ok = 1;
    }

    /* 4. Text "TRUE" -> DNA_BOOL 1 */
    memset(&out, 0, sizeof(out));
    if (dna_convert(call, &args[3], DNA_BOOL, &out) == DNA_OK &&
        out.kind == DNA_BOOL && out.as.integer == 1) {
        p->bool_ok = 1;
    }

    /* 5. Empty -> 0.0 for NUMBER and "" for TEXT */
    dna_value empty_v = dna_empty();
    dna_value out_n, out_t;
    memset(&out_n, 0, sizeof(out_n));
    memset(&out_t, 0, sizeof(out_t));
    if (dna_convert(call, &empty_v, DNA_NUMBER, &out_n) == DNA_OK &&
        out_n.kind == DNA_NUMBER && out_n.as.number == 0.0 &&
        dna_convert(call, &empty_v, DNA_TEXT, &out_t) == DNA_OK &&
        out_t.kind == DNA_TEXT && out_t.length == 0u) {
        p->empty_ok = 1;
    }

    /* 6. Error -> DNA_REFUSED; Array -> DNA_REFUSED; invalid kind -> DNA_BAD_ARGUMENT; NULL -> DNA_BAD_ARGUMENT */
    dna_value err_v = dna_empty();
    err_v.kind = DNA_ERROR;
    err_v.as.integer = 2015;
    p->err_refused = (dna_convert(call, &err_v, DNA_NUMBER, &out) == DNA_REFUSED) &&
                     (dna_convert(call, &err_v, DNA_TEXT, &out) == DNA_REFUSED);
    p->arr_refused = (dna_convert(call, &args[4], DNA_NUMBER, &out) == DNA_REFUSED) &&
                     (dna_convert(call, &args[4], DNA_TEXT, &out) == DNA_REFUSED);
    p->bad_kind = (dna_convert(call, &args[1], 99u, &out) == DNA_BAD_ARGUMENT);
    p->null_bad = (dna_convert(NULL, &args[1], DNA_NUMBER, &out) == DNA_BAD_ARGUMENT) &&
                  (dna_convert(call, NULL, DNA_NUMBER, &out) == DNA_BAD_ARGUMENT) &&
                  (dna_convert(call, &args[1], DNA_NUMBER, NULL) == DNA_BAD_ARGUMENT);

    /* Answer with DNA_DATE(46060.5) to test dna_answer date_1904 conversion too! */
    dna_value ans_date = dna_empty();
    ans_date.kind = DNA_DATE;
    ans_date.as.number = 46060.5;
    dna_answer(call, &ans_date);
}

static void test_sync_a9b172f4_ffi_suite(void) {
    /* 1. dna_convert + DNA_DATE (1904 calendar) + de-DE locale */
    {
        dna_settings s;
        memset(&s, 0, sizeof(s));
        s.size = sizeof(s);
        s.date_1904 = 1u;
        s.locale = u"de-DE";
        dna_engine *eng = NULL;
        CHECK(dna_engine_new(&s, &eng) == DNA_OK && eng != NULL, "sync1904 de-DE engine_new");

        /* dna_define rejects Excel built-in function name with DNA_BAD_ARGUMENT */
        CHECK(dna_define(eng, u"SUM", cb_silent, NULL) == DNA_BAD_ARGUMENT,
              "dna_define rejects built-in SUM");
        CHECK(dna_define(eng, u"sum", cb_silent, NULL) == DNA_BAD_ARGUMENT,
              "dna_define rejects lowercase built-in sum");

        ConvertProbe probe;
        memset(&probe, 0, sizeof(probe));
        CHECK(dna_define(eng, u"CONV_PROBE", cb_convert_probe, &probe) == DNA_OK,
              "dna_define CONV_PROBE");

        /* In 1904 calendar, 46060.5 (2026-02-07 noon) has serial 46060.5 - 1462 = 44598.5 */
        dna_formula *f = NULL;
        CHECK(dna_formula_new(eng, u"=CONV_PROBE(\"1.200,50\", 42.5, 44598.5, \"TRUE\", {1,2})", &f) == DNA_OK,
              "formula_new CONV_PROBE");
        const dna_table *t = NULL;
        CHECK(dna_formula_value(f, &t) == DNA_OK && t != NULL, "formula_value CONV_PROBE");
        if (t != NULL) {
            CHECK(t->cells[0].kind == DNA_NUMBER && t->cells[0].as.number == 44598.5,
                  "dna_answer converts DNA_DATE(46060.5) under 1904 calendar -> 44598.5");
            dna_free(t);
        }
        CHECK(probe.num_ok, "dna_convert de-DE '1.200,50' -> 1200.5");
        CHECK(probe.text_ok, "dna_convert number -> DNA_TEXT");
        CHECK(probe.date_ok, "dna_convert 1904 serial 44598.5 -> DNA_DATE 46060.5");
        CHECK(probe.bool_ok, "dna_convert 'TRUE' -> DNA_BOOL 1");
        CHECK(probe.empty_ok, "dna_convert empty -> 0.0 / ''");
        CHECK(probe.err_refused, "dna_convert error -> DNA_REFUSED");
        CHECK(probe.arr_refused, "dna_convert array -> DNA_REFUSED");
        CHECK(probe.bad_kind, "dna_convert invalid kind -> DNA_BAD_ARGUMENT");
        CHECK(probe.null_bad, "dna_convert NULL ptrs -> DNA_BAD_ARGUMENT");

        /* DNA_DATE in dna_call (scalar, range, array) and dna_formula_set under 1904 */
        dna_value d_val = dna_empty();
        d_val.kind = DNA_DATE;
        d_val.as.number = 46060.5;
        dna_table d_tbl = { 1u, 1u, &d_val };
        dna_value d_rng = dna_empty(); d_rng.kind = DNA_RANGE; d_rng.as.array = &d_tbl;
        dna_value d_arr = dna_array(&d_tbl);
        dna_value d_cases[3] = { d_val, d_rng, d_arr };
        for (int i = 0; i < 3; i++) {
            t = NULL;
            CHECK(dna_call(eng, u"YEAR", &d_cases[i], 1u, &t) == DNA_OK && t != NULL &&
                  t->cells[0].kind == DNA_NUMBER && t->cells[0].as.number == 2026.0,
                  "1904 dna_call YEAR(DNA_DATE) == 2026");
            dna_free(t);
        }
        CHECK(dna_formula_set(f, u"A1", &d_val, 1u) == DNA_OK, "1904 dna_formula_set DNA_DATE");
        CHECK(dna_formula_text(f, u"=YEAR(A1)") == DNA_OK, "formula_text =YEAR(A1)");
        t = NULL;
        CHECK(dna_formula_value(f, &t) == DNA_OK && t != NULL &&
              t->cells[0].kind == DNA_NUMBER && t->cells[0].as.number == 2026.0,
              "1904 dna_formula_value =YEAR(A1) == 2026");
        dna_free(t);

        /* Pre-1904 date rejected under 1904 calendar */
        dna_value d_early = dna_empty();
        d_early.kind = DNA_DATE;
        d_early.as.number = 1461.0;
        CHECK(dna_formula_set(f, u"A2", &d_early, 1u) == DNA_BAD_ARGUMENT,
              "1904 dna_formula_set rejects pre-1904 date 1461");

        /* dna_formula_name rejects cell address Q1 */
        CHECK(dna_formula_name(f, u"Q1", u"=10") == DNA_BAD_ARGUMENT,
              "dna_formula_name rejects cell address Q1");

        /* Formula.last caching: dna_formula_value -> dna_formula_steps returns identical RAND() */
        CHECK(dna_formula_text(f, u"=RAND()") == DNA_OK, "formula_text =RAND()");
        t = NULL;
        CHECK(dna_formula_value(f, &t) == DNA_OK && t != NULL, "RAND value");
        double rand_val = (t != NULL) ? t->cells[0].as.number : -1.0;
        dna_free(t);
        t = NULL;
        CHECK(dna_formula_steps(f, &t) == DNA_OK && t != NULL && t->rows == 1u &&
              f64_to_bits(t->cells[3].as.number) == f64_to_bits(rand_val),
              "Formula.last: dna_formula_steps matches last dna_formula_value RAND() bit-exact");
        dna_free(t);

        /* Single DNA_ARRAY in dna_formula_set (matching & mismatched shape) */
        dna_value grid[2] = { dna_number(11.0), dna_number(22.0) };
        dna_table gtbl = { 1u, 2u, grid };
        dna_value garr = dna_array(&gtbl);
        CHECK(dna_formula_set(f, u"C1:D1", &garr, 1u) == DNA_OK,
              "dna_formula_set accepts single matching DNA_ARRAY");
        CHECK(dna_formula_set(f, u"C1:C2", &garr, 1u) == DNA_BAD_ARGUMENT,
              "dna_formula_set rejects mismatched DNA_ARRAY shape");

        CHECK(dna_engine_free(eng) == DNA_OK, "sync1904 engine_free == DNA_OK");
    }

    /* 2. L3: DNA_UNSUPPORTED rejection, dna_set array, multi-cell Ctrl+Enter dna_enter, D1#, dna_why text */
    {
        dna_engine *eng = NULL;
        dna_workbook *book = NULL;
        CHECK(dna_engine_new(NULL, &eng) == DNA_OK && eng != NULL, "sync L3 engine_new");
        CHECK(dna_workbook_new(eng, &book) == DNA_OK && book != NULL, "sync L3 workbook_new");

        /* DNA_EMPTY with state == DNA_UNSUPPORTED rejected by dna_set & dna_call */
        dna_value unsup = dna_empty();
        unsup.state = DNA_UNSUPPORTED;
        CHECK(dna_set(book, u"A1", &unsup, 1u) == DNA_BAD_ARGUMENT,
              "dna_set rejects (DNA_EMPTY, DNA_UNSUPPORTED)");
        const dna_table *t = NULL;
        CHECK(dna_call(eng, u"ABS", &unsup, 1u, &t) == DNA_BAD_ARGUMENT,
              "dna_call rejects (DNA_EMPTY, DNA_UNSUPPORTED)");

        /* DNA_MISSING inside DNA_ARRAY promoted via has_blanks & decoded as empty */
        dna_value m_cells[2] = { dna_number(10.0), dna_missing() };
        dna_table m_tbl = { 1u, 2u, m_cells };
        dna_value m_arr = dna_array(&m_tbl);
        t = NULL;
        CHECK(dna_call(eng, u"COUNT", &m_arr, 1u, &t) == DNA_OK && t != NULL &&
              t->cells[0].as.number == 1.0,
              "COUNT({10, DNA_MISSING}) == 1");
        dna_free(t);

        /* Single DNA_ARRAY in dna_set */
        dna_value s_cells[3] = { dna_number(2.0), dna_number(3.0), dna_number(4.0) };
        dna_table s_tbl = { 3u, 1u, s_cells };
        dna_value s_arr = dna_array(&s_tbl);
        CHECK(dna_set(book, u"A1:A3", &s_arr, 1u) == DNA_OK, "dna_set accepts single 3x1 DNA_ARRAY");
        CHECK(dna_set(book, u"A1:C1", &s_arr, 1u) == DNA_BAD_ARGUMENT, "dna_set rejects mismatched DNA_ARRAY shape");

        /* Multi-cell Ctrl+Enter dna_enter relocating relative references */
        CHECK(dna_enter(book, u"B1:B3", u"=A1*10") == DNA_OK, "multi-cell Ctrl+Enter dna_enter B1:B3 =A1*10");
        t = NULL;
        CHECK(dna_get(book, u"B1:B3", &t) == DNA_OK && t != NULL && t->rows == 3u && t->columns == 1u &&
              t->cells[0].as.number == 20.0 && t->cells[1].as.number == 30.0 && t->cells[2].as.number == 40.0,
              "Ctrl+Enter relocated formulas give [20, 30, 40]");
        dna_free(t);

        /* Spill suffix D1# in dna_get */
        CHECK(dna_enter(book, u"D1", u"=SEQUENCE(3,2)") == DNA_OK, "enter D1 =SEQUENCE(3,2)");
        t = NULL;
        CHECK(dna_get(book, u"D1#", &t) == DNA_OK && t != NULL && t->rows == 3u && t->columns == 2u &&
              t->cells[0].as.number == 1.0 && t->cells[5].as.number == 6.0,
              "dna_get('D1#') resolves full 3x2 spill");
        dna_free(t);
        t = NULL;
        CHECK(dna_get(book, u"A1#", &t) == DNA_BAD_ARGUMENT,
              "dna_get('A1#') on non-spilling cell -> DNA_BAD_ARGUMENT");

        /* Human-readable dna_why sentence (calc_host::calculation_reason) */
        CHECK(dna_enter(book, u"F1", u"=CELL(\"filename\", A1)") == DNA_OK, "enter F1 =CELL(filename)");
        t = NULL;
        CHECK(dna_why(book, u"F1", &t) == DNA_OK && t != NULL && t->cells[0].kind == DNA_TEXT &&
              utf16_eq_ascii(t->cells[0].as.text, t->cells[0].length,
                             "DNA Calc cannot calculate CELL with these arguments yet."),
              "dna_why returns exact calc_host::calculation_reason sentence");
        dna_free(t);

        CHECK(dna_workbook_close(book) == DNA_OK, "sync L3 workbook_close == DNA_OK");
        CHECK(dna_engine_free(eng) == DNA_OK, "sync L3 engine_free == DNA_OK");
    }
    CHECK_TRAP_ZERO("after sync a9b172f4 FFI suite");
}

int main(void) {
    test_layer1_settings_processor_version();
    test_layer1_utf16_utf8_copy_values_errors();
#if defined(__x86_64__) && (defined(__GNUC__) || defined(__clang__))
    test_x86_64_host_fpu_guard();
#endif
    test_pthread_wrong_thread();
    test_layer2_formulas_and_udfs();
    test_layer3_workbooks_policy_deferred();
    test_non_ascii_error_strings_no_trap();
    test_layer3_multi_area_udf();
    test_pthread_contention_and_free_under_load();
    test_sync_a9b172f4_ffi_suite();

    CHECK_TRAP_ZERO("final global dnacalc_rt_last_trap_code() == 0");

    printf("test_abi_full: passed=%d failed=%d trap=%u\n",
           g_passed, g_failed, dnacalc_rt_last_trap_code());
    return (g_failed == 0 && dnacalc_rt_last_trap_code() == 0u) ? 0 : 1;
}
