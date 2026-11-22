# Planted-violation corpus, v1

Generated 2026-11-22 (v1.1, seed 20261122) by `generate_corpus.py` from upstream
fixtures in `Ref+Fun+MockData/api_mock`:

- `financial_reports.*.json` supplies the announcement excerpt, which is the
  upstream evidence text.
- `financial_indicators.*.json` supplies deterministic metrics.

The brief's own CALCULATION section is never used as evidence. The harness
(`crates/wb-e2e/tests/eval_corpus.rs`) passes only the evidence pack to
`facts_from_sources`, so a value check cannot verify the brief against itself.

## Regenerate and run

```
python workbench/eval/generate_corpus.py
cargo test --offline -p wb-e2e --test eval_corpus -- --nocapture
```

## Structure

49 cases from 7 distinct base tasks. Each case is one short INFERENCE sentence,
one evidence pack with structured facts, and one label:

- `value`: `pass` or `flag` (the supervisor's red verdict).
- `binding`: `ok`, `mismatch`, or `unsupported` (advisory).

Seven conditions, seven cases each: `clean_amount`, `invented_difference`,
`near_miss_outside` (2% above the evidence amount), `within_tolerance` (0.5%),
`wrong_account`, `wrong_period`, `wrong_scope`.

v1.1 fixes four v1 defects: the planted invented number is drawn per base from
a seeded RNG (v1 reused `1652万元` in all 56 cases); the duplicate 德冠新材 base
`jizhi` is dropped (same announcement and event id as `deguan`, and a wrong
ticker in its task id); excerpt amounts are converted using their 万元/亿元/元
suffix before the collision guard; and growth facts carry `base_metric_id` so
account attribution is possible for percentages. The harness asserts 7 distinct
announcements and 7 distinct planted numbers, so these cannot regress silently.

## Result, 2026-11-22

| Condition | TP | FP | FN | TN | Advisory |
|---|---:|---:|---:|---:|---:|
| clean_amount | 0 | 0 | 0 | 7 | 0/0 |
| invented_difference | 7 | 0 | 0 | 0 | 0/0 |
| near_miss_outside | 7 | 0 | 0 | 0 | 0/0 |
| within_tolerance | 0 | 0 | 0 | 7 | 0/0 |
| wrong_account | 0 | 0 | 0 | 7 | 7/7 |
| wrong_period | 0 | 0 | 0 | 7 | 7/7 |
| wrong_scope | 0 | 0 | 0 | 7 | 7/7 |
| **Total** | **14** | **0** | **0** | **35** | **21/21** |

Value recall on planted invented numbers: 100%. False blocks on clean text: 0.

## What this result is and is not

This is a deterministic regression oracle for the checker, not a measured
performance claim about the research agent. The violations were written by the
same person who wrote the checker, from a small set of fixtures, and the cases
share evidence packs in groups of seven. The effective sample for any
confidence interval is **7 base tasks**, not 49 independent observations.

Do not report "100% precision" from this table. Report: "the checker passes a
49-case planted-oracle suite built from seven fixture announcements, with zero
false blocks on clean controls." A claim about real model output needs briefs
written by the upstream agent and labels adjudicated independently.

Two further limitations, not fixed here: the upstream indicator files stamp
`period: 2026Q4` while the generated facts are stamped `2026M9` from the
nine-month excerpt, so the period label is inherited from the fixture rather
than reconciled; and the corpus uses local indicator facts, not the
supervisor's live eight-fact vocabulary (`revenue_yoy`, `net_profit_yoy`, ...),
so no figure here transfers directly to his service.
