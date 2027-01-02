/* Campaign 1 in-memory adaptation of $DNACALC_ROOT/crates/calc-hosting-ffi/examples/loan.c:
 * - Mirrors lines 1-61 byte-for-byte against examples/expected/loan.c.txt (lines 1-7):
 *   RATE_FOR C UDF callback + PMT + dynamic recalc + =B4*B2-B1 workbook steps.
 * - Explicitly verifies Campaign 2 deferred calls (dna_member, dna_workbook_save)
 *   return DNA_NOT_MODELLED (3) with non-empty UTF-16 dna_last_error, and that
 *   dnacalc_rt_last_trap_code() == 0.
 */
#include <dnacalc.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

extern uint32_t dnacalc_rt_last_trap_code(void);

static dna_engine *engine;

static void say(FILE *to, const dna_char *text, size_t units) { /* for a terminal, which takes UTF-8 */
    char words[600];
    if (dna_to_utf8(text, units, words, sizeof words, NULL) == DNA_OK) fputs(words, to);
}

static void must(int32_t status) {
    if (status != DNA_OK) {
        const dna_char *why = dna_last_error(engine);
        fprintf(stderr, "DNA Calc (%d): ", status);
        say(stderr, why, dna_length(why));
        fputc('\n', stderr);
        exit(1);
    }
}

static double amount(const dna_value *cell) { /* DNA_OK says that the call worked; the cell can still have an error or a text */
    if (cell->kind != DNA_NUMBER) {
        if (cell->kind == DNA_ERROR) fprintf(stderr, "there is no amount: Excel's error %d\n", (int)cell->as.integer);
        else fprintf(stderr, "there is no amount: the cell has a value of kind %d\n", cell->kind);
        exit(1);
    }
    return cell->as.number;
}

static void expect_not_modelled(const char *label, int32_t status) {
    if (status != DNA_NOT_MODELLED) {
        fprintf(stderr, "FAIL (%s): expected DNA_NOT_MODELLED (%d), got %d\n",
                label, DNA_NOT_MODELLED, status);
        exit(1);
    }
    const dna_char *why = dna_last_error(engine);
    if (why == NULL || dna_length(why) == 0) {
        fprintf(stderr, "FAIL (%s): expected non-empty UTF-16 dna_last_error\n", label);
        exit(1);
    }
}

/* =RATE_FOR(score): our own function, as a cell uses it */
static void DNA_API rate_for(void *user, dna_call_context *call, const dna_value *arguments, uint32_t count) {
    const double *table = (const double *)user;
    if (count != 1 || arguments[0].kind != DNA_NUMBER) return; /* #VALUE! */
    dna_value rate = dna_number(table[arguments[0].as.number >= 700]);
    dna_answer(call, &rate);
}

int main(void) {
    static const double rates[] = {0.115, 0.0925};
    dna_workbook *book = NULL;
    const dna_table *t = NULL;

    must(dna_engine_new(NULL, &engine));
    must(dna_define(engine, u"RATE_FOR", rate_for, (void *)rates));
    must(dna_workbook_new(engine, &book));

    dna_value given[] = {
        dna_text(u"Amount"), dna_number(250000),
        dna_text(u"Months"), dna_number(240),
        dna_text(u"Score"),  dna_number(712)
    };
    must(dna_set(book, u"A1:B3", given, 6));
    must(dna_enter(book, u"A4", u"Payment"));
    must(dna_enter(book, u"B4", u"=PMT(RATE_FOR(B3)/12, B2, -B1)"));
    must(dna_get(book, u"B4", &t));
    printf("payment at 712: %.2f\n", amount(t->cells));
    dna_free(t);

    dna_value score = dna_number(640);
    must(dna_set(book, u"B3", &score, 1));
    must(dna_get(book, u"B4", &t));
    printf("payment at 640: %.2f\n", amount(t->cells));
    dna_free(t);

    /* How a cell's formula came to its value: start, length, depth and value of each part. */
    const dna_char *profit = u"=B4*B2-B1";
    must(dna_enter(book, u"B5", profit));
    must(dna_workbook_steps(book, u"B5", &t));
    for (const dna_value *step = t->cells; step < t->cells + 4 * t->rows; step += 4) {
        printf("  ");
        say(stdout, profit + (int)step[0].as.number, (size_t)step[1].as.number);
        printf(" = %.2f\n", amount(&step[3]));
    }
    dna_free(t);

    /* Campaign 2 deferred calls from loan.c lines 62-72 must honestly return DNA_NOT_MODELLED. */
    dna_value cells = dna_text(u"A1:A4");
    t = NULL;
    expect_not_modelled("dna_member(Range)", dna_member(book, 0, u"Range", DNA_GET, &cells, 1, &t));
    expect_not_modelled("dna_workbook_save(loan.xlsx)", dna_workbook_save(book, u"loan.xlsx"));

    must(dna_engine_free(engine));

    uint32_t trap = dnacalc_rt_last_trap_code();
    if (trap != 0u) {
        fprintf(stderr, "FAIL: dnacalc_rt_last_trap_code() == %u (expected 0)\n", trap);
        return 1;
    }
    return 0;
}
