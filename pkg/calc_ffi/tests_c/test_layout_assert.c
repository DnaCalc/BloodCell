/* Chunk 5 Gate G5: Compile-time layout & macro-hygiene proof between the
 * official $DNACALC_ROOT C headers and BloodCell's generated dnacalc_blood.h.
 *
 * Compile with:
 *   cc -std=c11 -Wall -Wextra -Werror -pedantic -pthread \
 *      -I "$DNACALC_ROOT/crates/calc-ffi-functions/include" \
 *      -I "$DNACALC_ROOT/crates/calc-ffi-formulas/include" \
 *      -I "$DNACALC_ROOT/crates/calc-hosting-ffi/include" \
 *      -I target/blood \
 *      pkg/calc_ffi/tests_c/test_layout_assert.c ...
 */

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>

/* Temporarily rename ONLY the 52 lowercase dna_* function identifiers while
 * including Blood's generated header so its calc_ffi_Dna* struct prototypes do
 * not collide with the official dna_* prototypes using opaque dna_engine* etc.
 * Struct tags, union fields, dnacalc_rt_* hooks, and ANY DNA_* macros remain
 * completely untouched so macro collisions would fail compilation below. */
#define dna_allow_macros          blood_hdr_dna_allow_macros
#define dna_answer                blood_hdr_dna_answer
#define dna_calculate             blood_hdr_dna_calculate
#define dna_call                  blood_hdr_dna_call
#define dna_call_at               blood_hdr_dna_call_at
#define dna_class                 blood_hdr_dna_class
#define dna_complete              blood_hdr_dna_complete
#define dna_convert               blood_hdr_dna_convert
#define dna_copy                  blood_hdr_dna_copy
#define dna_define                blood_hdr_dna_define
#define dna_engine_free           blood_hdr_dna_engine_free
#define dna_engine_new            blood_hdr_dna_engine_new
#define dna_enter                 blood_hdr_dna_enter
#define dna_excel_version         blood_hdr_dna_excel_version
#define dna_formula_free          blood_hdr_dna_formula_free
#define dna_formula_name          blood_hdr_dna_formula_name
#define dna_formula_new           blood_hdr_dna_formula_new
#define dna_formula_part          blood_hdr_dna_formula_part
#define dna_formula_place         blood_hdr_dna_formula_place
#define dna_formula_problems      blood_hdr_dna_formula_problems
#define dna_formula_reads         blood_hdr_dna_formula_reads
#define dna_formula_set           blood_hdr_dna_formula_set
#define dna_formula_shown         blood_hdr_dna_formula_shown
#define dna_formula_steps         blood_hdr_dna_formula_steps
#define dna_formula_text          blood_hdr_dna_formula_text
#define dna_formula_value         blood_hdr_dna_formula_value
#define dna_free                  blood_hdr_dna_free
#define dna_from_utf8             blood_hdr_dna_from_utf8
#define dna_functions             blood_hdr_dna_functions
#define dna_get                   blood_hdr_dna_get
#define dna_give_file             blood_hdr_dna_give_file
#define dna_highlight             blood_hdr_dna_highlight
#define dna_last_error            blood_hdr_dna_last_error
#define dna_length                blood_hdr_dna_length
#define dna_member                blood_hdr_dna_member
#define dna_parameters            blood_hdr_dna_parameters
#define dna_processor             blood_hdr_dna_processor
#define dna_read_files_with       blood_hdr_dna_read_files_with
#define dna_release               blood_hdr_dna_release
#define dna_set                   blood_hdr_dna_set
#define dna_to_utf8               blood_hdr_dna_to_utf8
#define dna_version               blood_hdr_dna_version
#define dna_why                   blood_hdr_dna_why
#define dna_workbook_close        blood_hdr_dna_workbook_close
#define dna_workbook_formula      blood_hdr_dna_workbook_formula
#define dna_workbook_new          blood_hdr_dna_workbook_new
#define dna_workbook_open         blood_hdr_dna_workbook_open
#define dna_workbook_open_bytes   blood_hdr_dna_workbook_open_bytes
#define dna_workbook_part         blood_hdr_dna_workbook_part
#define dna_workbook_save         blood_hdr_dna_workbook_save
#define dna_workbook_save_bytes   blood_hdr_dna_workbook_save_bytes
#define dna_workbook_steps        blood_hdr_dna_workbook_steps

#include <dnacalc_blood.h>

#undef dna_allow_macros
#undef dna_answer
#undef dna_calculate
#undef dna_call
#undef dna_call_at
#undef dna_class
#undef dna_complete
#undef dna_convert
#undef dna_copy
#undef dna_define
#undef dna_engine_free
#undef dna_engine_new
#undef dna_enter
#undef dna_excel_version
#undef dna_formula_free
#undef dna_formula_name
#undef dna_formula_new
#undef dna_formula_part
#undef dna_formula_place
#undef dna_formula_problems
#undef dna_formula_reads
#undef dna_formula_set
#undef dna_formula_shown
#undef dna_formula_steps
#undef dna_formula_text
#undef dna_formula_value
#undef dna_free
#undef dna_from_utf8
#undef dna_functions
#undef dna_get
#undef dna_give_file
#undef dna_highlight
#undef dna_last_error
#undef dna_length
#undef dna_member
#undef dna_parameters
#undef dna_processor
#undef dna_read_files_with
#undef dna_release
#undef dna_set
#undef dna_to_utf8
#undef dna_version
#undef dna_why
#undef dna_workbook_close
#undef dna_workbook_formula
#undef dna_workbook_new
#undef dna_workbook_open
#undef dna_workbook_open_bytes
#undef dna_workbook_part
#undef dna_workbook_save
#undef dna_workbook_save_bytes
#undef dna_workbook_steps

/* Guardrail #3: dnacalc_blood.h MUST NOT emit any #define DNA_* macros that
 * could collide with the official enum constants in dnacalc*.h. */
#if defined(DNA_OK) || defined(DNA_BAD_ARGUMENT) || defined(DNA_REFUSED) || \
    defined(DNA_NOT_MODELLED) || defined(DNA_WRONG_THREAD) || defined(DNA_FAILED) || \
    defined(DNA_EMPTY) || defined(DNA_NUMBER) || defined(DNA_TEXT) || \
    defined(DNA_BOOL) || defined(DNA_ERROR) || defined(DNA_ARRAY) || \
    defined(DNA_MISSING) || defined(DNA_INTEGER) || defined(DNA_DATE) || \
    defined(DNA_CURRENCY) || defined(DNA_OBJECT) || defined(DNA_RANGE) || \
    defined(DNA_ENTERED) || defined(DNA_CALCULATED) || defined(DNA_FROM_FILE) || \
    defined(DNA_OUT_OF_DATE) || defined(DNA_UNSUPPORTED) || \
    defined(DNA_PROCESSOR_DEFAULT) || defined(DNA_PROCESSOR_THIS) || \
    defined(DNA_PROCESSOR_INTEL) || defined(DNA_PROCESSOR_AMD) || \
    defined(DNA_MACROS_OFF) || defined(DNA_MACROS_GUARDED) || \
    defined(DNA_MACROS_UNGUARDED) || defined(DNA_GET) || \
    defined(DNA_PUT) || defined(DNA_CALL)
#error "dnacalc_blood.h illegally defined a DNA_* macro!"
#endif

/* Include all three official $DNACALC_ROOT cumulative headers. */
#include <dnacalc_functions.h>
#include <dnacalc_formulas.h>
#include <dnacalc.h>

/* 1. Exact absolute size & alignment checks (64-bit ABI, B1-1). */
_Static_assert(sizeof(dna_char) == sizeof(uint16_t), "dna_char size");
_Static_assert(sizeof(dna_value) == 16, "sizeof(dna_value) == 16");
_Static_assert(_Alignof(dna_value) == 8, "_Alignof(dna_value) == 8");
_Static_assert(sizeof(dna_table) == 16, "sizeof(dna_table) == 16");
_Static_assert(_Alignof(dna_table) == 8, "_Alignof(dna_table) == 8");
_Static_assert(sizeof(dna_settings) == 40, "sizeof(dna_settings) == 40");
_Static_assert(_Alignof(dna_settings) == 8, "_Alignof(dna_settings) == 8");
_Static_assert(offsetof(dna_settings, processor) == 32, "FIRST_SETTINGS == 32");

/* 2. Exact sizeof / _Alignof / offsetof equality: dna_value vs calc_ffi_DnaValue. */
_Static_assert(sizeof(dna_value) == sizeof(calc_ffi_DnaValue), "dna_value vs calc_ffi_DnaValue size");
_Static_assert(_Alignof(dna_value) == _Alignof(calc_ffi_DnaValue), "dna_value vs calc_ffi_DnaValue align");
_Static_assert(offsetof(dna_value, kind) == offsetof(calc_ffi_DnaValue, kind), "dna_value.kind offset");
_Static_assert(offsetof(dna_value, state) == offsetof(calc_ffi_DnaValue, state), "dna_value.state offset");
_Static_assert(offsetof(dna_value, length) == offsetof(calc_ffi_DnaValue, length), "dna_value.length offset");
_Static_assert(offsetof(dna_value, as) == offsetof(calc_ffi_DnaValue, payload), "dna_value.as offset");
_Static_assert(offsetof(dna_value, kind) == 0, "dna_value.kind == 0");
_Static_assert(offsetof(dna_value, state) == 2, "dna_value.state == 2");
_Static_assert(offsetof(dna_value, length) == 4, "dna_value.length == 4");
_Static_assert(offsetof(dna_value, as) == 8, "dna_value.as == 8");

/* Union payload member size parity. */
_Static_assert(sizeof(((dna_value *)0)->as) == sizeof(calc_ffi_DnaAs), "union size");
_Static_assert(sizeof(((dna_value *)0)->as.number) == sizeof(((calc_ffi_DnaAs *)0)->number), "as.number size");
_Static_assert(sizeof(((dna_value *)0)->as.integer) == sizeof(((calc_ffi_DnaAs *)0)->integer), "as.integer size");
_Static_assert(sizeof(((dna_value *)0)->as.text) == sizeof(((calc_ffi_DnaAs *)0)->text), "as.text size");
_Static_assert(sizeof(((dna_value *)0)->as.array) == sizeof(((calc_ffi_DnaAs *)0)->array), "as.array size");
_Static_assert(sizeof(((dna_value *)0)->as.object) == sizeof(((calc_ffi_DnaAs *)0)->object), "as.object size");

/* 3. Exact sizeof / _Alignof / offsetof equality: dna_table vs calc_ffi_DnaTable. */
_Static_assert(sizeof(dna_table) == sizeof(calc_ffi_DnaTable), "dna_table vs calc_ffi_DnaTable size");
_Static_assert(_Alignof(dna_table) == _Alignof(calc_ffi_DnaTable), "dna_table vs calc_ffi_DnaTable align");
_Static_assert(offsetof(dna_table, rows) == offsetof(calc_ffi_DnaTable, rows), "dna_table.rows offset");
_Static_assert(offsetof(dna_table, columns) == offsetof(calc_ffi_DnaTable, columns), "dna_table.columns offset");
_Static_assert(offsetof(dna_table, cells) == offsetof(calc_ffi_DnaTable, cells), "dna_table.cells offset");
_Static_assert(offsetof(dna_table, rows) == 0, "dna_table.rows == 0");
_Static_assert(offsetof(dna_table, columns) == 4, "dna_table.columns == 4");
_Static_assert(offsetof(dna_table, cells) == 8, "dna_table.cells == 8");

/* 4. Exact sizeof / _Alignof / offsetof equality: dna_settings vs calc_ffi_DnaSettings. */
_Static_assert(sizeof(dna_settings) == sizeof(calc_ffi_DnaSettings), "dna_settings vs calc_ffi_DnaSettings size");
_Static_assert(_Alignof(dna_settings) == _Alignof(calc_ffi_DnaSettings), "dna_settings vs calc_ffi_DnaSettings align");
_Static_assert(offsetof(dna_settings, size) == offsetof(calc_ffi_DnaSettings, size), "dna_settings.size offset");
_Static_assert(offsetof(dna_settings, date_1904) == offsetof(calc_ffi_DnaSettings, date_1904), "dna_settings.date_1904 offset");
_Static_assert(offsetof(dna_settings, locale) == offsetof(calc_ffi_DnaSettings, locale), "dna_settings.locale offset");
_Static_assert(offsetof(dna_settings, now) == offsetof(calc_ffi_DnaSettings, now), "dna_settings.now offset");
_Static_assert(offsetof(dna_settings, seed) == offsetof(calc_ffi_DnaSettings, seed), "dna_settings.seed offset");
_Static_assert(offsetof(dna_settings, processor) == offsetof(calc_ffi_DnaSettings, processor), "dna_settings.processor offset");
_Static_assert(offsetof(dna_settings, excel_version) == offsetof(calc_ffi_DnaSettings, excel_version), "dna_settings.excel_version offset");
_Static_assert(offsetof(dna_settings, size) == 0, "dna_settings.size == 0");
_Static_assert(offsetof(dna_settings, date_1904) == 4, "dna_settings.date_1904 == 4");
_Static_assert(offsetof(dna_settings, locale) == 8, "dna_settings.locale == 8");
_Static_assert(offsetof(dna_settings, now) == 16, "dna_settings.now == 16");
_Static_assert(offsetof(dna_settings, seed) == 24, "dna_settings.seed == 24");
_Static_assert(offsetof(dna_settings, processor) == 32, "dna_settings.processor == 32");
_Static_assert(offsetof(dna_settings, excel_version) == 36, "dna_settings.excel_version == 36");

/* 5. Official enum discriminants remain intact. */
_Static_assert(DNA_OK == 0 && DNA_BAD_ARGUMENT == 1 && DNA_REFUSED == 2 &&
               DNA_NOT_MODELLED == 3 && DNA_WRONG_THREAD == 4 && DNA_FAILED == 5,
               "status enum values");
_Static_assert(DNA_EMPTY == 0 && DNA_NUMBER == 1 && DNA_TEXT == 2 &&
               DNA_BOOL == 3 && DNA_ERROR == 4 && DNA_ARRAY == 5 &&
               DNA_MISSING == 6 && DNA_INTEGER == 7 && DNA_DATE == 8 &&
               DNA_CURRENCY == 9 && DNA_OBJECT == 10 && DNA_RANGE == 11,
               "kind enum values");
_Static_assert(DNA_ENTERED == 0 && DNA_CALCULATED == 1 && DNA_FROM_FILE == 2 &&
               DNA_OUT_OF_DATE == 3 && DNA_UNSUPPORTED == 4,
               "state enum values");
_Static_assert(DNA_PROCESSOR_DEFAULT == 0 && DNA_PROCESSOR_THIS == 1 &&
               DNA_PROCESSOR_INTEL == 2 && DNA_PROCESSOR_AMD == 3,
               "processor enum values");
_Static_assert(DNA_MACROS_OFF == 0 && DNA_MACROS_GUARDED == 1 &&
               DNA_MACROS_UNGUARDED == 2,
               "macros enum values");
_Static_assert(DNA_GET == 0 && DNA_PUT == 1 && DNA_CALL == 2,
               "member how enum values");

int main(void) {
    uint32_t ver = dna_version();
    int32_t trap = dnacalc_rt_last_trap_code();
    if (ver != 1u) {
        fprintf(stderr, "FAIL: dna_version() returned %u (expected 1)\n", ver);
        return 1;
    }
    if (trap != 0) {
        fprintf(stderr, "FAIL: dnacalc_rt_last_trap_code() returned %d (expected 0)\n", trap);
        return 1;
    }
    printf("test_layout_assert: PASS (dna_value=16B, dna_table=16B, dna_settings=40B, processor@32, 0 macro collisions, version=%u, trap=%d)\n",
           ver, trap);
    return 0;
}
