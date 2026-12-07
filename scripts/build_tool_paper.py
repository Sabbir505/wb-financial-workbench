"""Build the four-to-six page WB tool paper as a DOCX.

The paper describes the review workflow and the reproduction package only.
It makes no claim about human reviewers, detection rates in practice, or review time.
"""

import os
from pathlib import Path

from docx import Document
from docx.enum.table import WD_TABLE_ALIGNMENT
from docx.enum.text import WD_ALIGN_PARAGRAPH
from docx.oxml import OxmlElement
from docx.oxml.ns import qn
from docx.shared import Cm, Pt

OUT = Path(os.environ.get('RELAY_OUTPUT') or r'D:\artifect\gallery\docs\WB-tool-paper-v0.1.0.docx')

doc = Document()
sec = doc.sections[0]
sec.page_width, sec.page_height = Cm(21.0), Cm(29.7)
sec.left_margin = sec.right_margin = Cm(2.5)
sec.top_margin = sec.bottom_margin = Cm(2.5)


def font(style, size, bold=False, ea='SimSun'):
    style.font.name = 'Times New Roman'
    style.font.size = Pt(size)
    style.font.bold = bold
    rf = style.element.get_or_add_rPr().get_or_add_rFonts()
    rf.set(qn('w:ascii'), 'Times New Roman')
    rf.set(qn('w:hAnsi'), 'Times New Roman')
    rf.set(qn('w:eastAsia'), ea)


font(doc.styles['Normal'], 10.5)
doc.styles['Normal'].paragraph_format.space_after = Pt(6)
for name, size in [('Heading 1', 14), ('Heading 2', 11.5)]:
    st = doc.styles[name]
    font(st, size, bold=True, ea='Microsoft YaHei')
    st.paragraph_format.space_before = Pt(12)
    st.paragraph_format.space_after = Pt(6)
    st.paragraph_format.keep_with_next = True


def para(text, first_line=False):
    p = doc.add_paragraph()
    if first_line:
        p.paragraph_format.first_line_indent = Cm(0.7)
    p.add_run(text)
    return p


def bullet(text):
    doc.add_paragraph(text, style='List Bullet')


def table(header, rows):
    t = doc.add_table(rows=1, cols=len(header))
    t.style = 'Table Grid'
    t.alignment = WD_TABLE_ALIGNMENT.CENTER
    for j, label in enumerate(header):
        r = t.rows[0].cells[j].paragraphs[0].add_run(label)
        r.bold = True
        r.font.size = Pt(9)
    for row in rows:
        cells = t.add_row().cells
        for j, value in enumerate(row):
            r = cells[j].paragraphs[0].add_run(value)
            r.font.size = Pt(9)
    doc.add_paragraph()


p = doc.add_paragraph()
p.alignment = WD_ALIGN_PARAGRAPH.CENTER
p.add_run('The WB Review Workbench: A Reproducible Review Workflow\nand Package for AI-Written Financial Briefs').bold = True
p = doc.add_paragraph()
p.alignment = WD_ALIGN_PARAGRAPH.CENTER
p.add_run('Sabbir Hossain · Nanjing University of Posts and Telecommunications · v0.1.0 · 2026-12-07')
doc.add_paragraph()

doc.add_heading('Abstract', level=1)
para('AI-written financial research briefs mix quoted figures with figures the model computes while writing. The WB workbench is a Windows desktop artifact that places a deterministic numeric traceability check between brief generation and a human signature. This paper describes the review workflow and the reproduction package. It reports what the package checks and how to rerun those checks. It does not claim that the workflow changes reviewer detection, review time, or any other human outcome: no human-subject study was run.', first_line=True)
para('Keywords: financial report events, numeric traceability, deterministic guardrail, review workflow, reproduction package, local-first audit.', first_line=True)

doc.add_heading('1. Problem and scope', level=1)
para('A Chinese A-share issuer publishes a periodic report. A language model writes a brief with FACT, CALCULATION, INFERENCE and CHECK sections. FACT and CALCULATION hold source text and tool output. INFERENCE holds the narrative a reviewer signs. In that narrative a sourced figure and a model-computed difference are typographically identical. The seed case comes from 斯迪克 2026Q3: the model wrote that deducted profit was below net profit by about 1652万, a subtraction of two reported figures that appears nowhere in the evidence as a listed value.', first_line=True)
para('The workbench addresses the review boundary only. It does not collect filings, extract entities, own an ontology database, or write the brief. Those steps belong to the research service. The workbench consumes briefs and frozen evidence over numbered interface channels I1 to I9, and it offers twelve functions F1 to F12. The central design rule is that the model never decides: every number in a model-written brief must trace to a deterministic tool output or an announcement excerpt, and untraceable numbers are red-flagged before approval.', first_line=True)

doc.add_heading('2. Artifact', level=1)
para('The artifact is a Rust workspace with four crates. wb-core holds the contract-v3 models, the I2 vault parser, the F4 value and binding guardrail, the F6 line diff, the F7 hash-chained audit log, the F8 MCP client and the I1 webhook listener. wb-mock is a stand-in research service that serves frozen fixtures over HTTP on port 8020 with live state transitions, idempotent replay and 409 conflicts. wb-app is the bilingual Windows GPUI desktop application. wb-e2e drives the workflow over real HTTP.', first_line=True)
para('The guardrail has no language model in the loop. It extracts numbers from INFERENCE, builds an evidence set from deterministic metrics and the announcement excerpt, and accepts a match within 1% relative tolerance with a 0.02 percentage-point floor for percentages. Differences and computed ratios never count as evidence. A binding verdict checks metric, base metric, period, scope and unit; a metadata verdict checks the direct or transmission frame. Both are advisory and never change value acceptance.', first_line=True)

doc.add_heading('3. Review workflow', level=1)
para('The workflow is a closed loop from announcement event to local audit record. Each stage has an observable input and output so the whole path can be replayed from a clean checkout.', first_line=True)
table(['Stage', 'Input and output'], [
    ('Event and vault', 'The research service writes a versioned brief to the I2 vault; an I1 webhook notifies the workbench. The notification is a trigger only.'),
    ('Inbox', 'The F5 inbox lists tasks with status and company filters. F12 orders them by an importance-by-urgency rule computed in the workbench.'),
    ('Detail', 'The F2 view shows FACT, CALCULATION, INFERENCE and CHECK with a data-cutoff badge. F4 underlines numbers with no evidence match; F11 exposes the announcement, metrics and evidence pack.'),
    ('Decision', 'The reviewer approves, rejects, or approves-as-revised. Revision uses the F6 live diff; the original stays as {task_id}.v1.md and the version bumps.'),
    ('Submission', 'F8 sends the decision over the I3 MCP channel with an idempotency key. A replay with the same key returns the same receipt; a conflicting key returns 409.'),
    ('State and audit', 'The service moves the task from WAITING_REVIEW to SUCCEEDED or CANCELLED. F7 appends a hash-chained local JSONL record and can export it as JSON.'),
])
para('The human remains the only actor that approves a brief. The checker annotates and never blocks or approves by itself. The audit record keeps the verdict, reviewer, receipt, flag tokens and the original and revised INFERENCE text, so a later reader can reconstruct what the reviewer saw.', first_line=True)

doc.add_heading('4. Reproduction package', level=1)
para('The package pins inputs, code and commands. The frozen corpus in report(1)/report and report(2)/report contains 66 Chinese briefs, 66 English reading translations and 66 frozen input files. Sixteen briefs have model-written INFERENCE sections; fifty are explicit-blank outputs. The planted-oracle corpus, the scorer, the adjudication sheets and the experiment harnesses live under workbench/eval. The evaluation freeze is tag thesis-eval-v1 at commit 3713ea6. Dependency versions are pinned in workbench/Cargo.lock. The workspace is version 0.1.0 and MIT licensed.', first_line=True)
table(['Check', 'Command or artifact'], [
    ('Full test suite', 'cd workbench && cargo test --offline -j 1'),
    ('Planted-oracle regression', 'workbench/eval/planted-corpus-v1.json; wb-e2e/tests/eval_corpus.rs'),
    ('Frozen-brief scorer', 'workbench/eval/upstream-full-sheet.csv; wb-e2e/tests/eval_upstream_full.rs'),
    ('Replay and ordering', 'workbench/eval/exp-2-4c-results.md; workbench/eval/exp-2-4b-results.md'),
    ('Interface walkthrough', 'workbench/screenshots; wb-app --selfcheck-e2e against a local wb-mock on port 8020'),
])
para('Mechanical results shipped with the package: the full suite passes 188 tests in the current tree, with 182 at commit 4c578cd; the planted oracle records 14 true flags, zero false flags, zero misses and 35 true negatives over 49 cases; the six-scenario replay passes 6 of 6. The oracle has seven base tasks and shares labels with the checker, so it is a regression gate rather than a performance estimate. These numbers describe the artifact under fixed inputs. They are not measurements of people.', first_line=True)

doc.add_heading('5. What the package does not claim', level=1)
para('No human reviewer was recruited, and no ethics approval was sought. The five adjudicators and the reviewer on/off simulation used language-model agents; their labels are correlated and are not human labels. The package therefore makes no claim that the flag improves human detection, reduces review time, or changes automation bias. It also makes no claim that a traceable brief is financially correct: a flagged difference can be arithmetically right, and a value match can still attach a number to the wrong account. Binding and metadata verdicts are advisory.', first_line=True)
para('The limitation is deliberate. The workflow and its reproduction package are the contribution here. Claims about human review need a separate study with human participants and a truth set that is independent of the checker.', first_line=True)

doc.add_heading('6. Conclusion', level=1)
para('The WB workbench implements a review boundary in which the model writes, a deterministic checker annotates, and a human decides. The artifact, the frozen corpus, the harnesses and the pinned build make that boundary reproducible from a clean checkout. This paper reports the workflow and the package, not an effect on reviewers.', first_line=True)

doc.add_heading('References', level=1)
for ref in [
    '[1] Stolfo, A. et al. Groundedness in Retrieval-augmented Long-form Generation: An Empirical Study. NAACL 2024 Findings. https://arxiv.org/abs/2404.07060',
    '[2] Zhu, T., White, M., Liu, X., Liu, X.-Y. NumTrace: Auditing the Number Provenance of Financial Analyst Agents. arXiv:2610.34887, 2026.',
    '[3] Haas, J. et al. LoRe: A Programming Model for Verifiably Safe Local-First Software. ACM TOPLAS 46(1), 2024. https://arxiv.org/abs/2304.07133',
    '[4] Hevner, A. R., March, S. T., Park, J., Ram, S. Design Science in Information Systems Research. MIS Quarterly 28(1), 2004: 75-106.',
    '[5] Peffers, K., Tuunanen, T., Rothenberger, M. A., Chatterjee, S. A Design Science Research Methodology for Information Systems Research. JMIS 24(3), 2007: 45-77.',
]:
    p = doc.add_paragraph()
    p.paragraph_format.left_indent = Cm(0.5)
    p.paragraph_format.first_line_indent = Cm(-0.5)
    run = p.add_run(ref)
    run.font.size = Pt(9)

doc.core_properties.title = 'The WB Review Workbench: A Reproducible Review Workflow and Package'
doc.core_properties.author = 'Sabbir Hossain'
OUT.parent.mkdir(parents=True, exist_ok=True)
doc.save(OUT)
print('SAVED ' + str(OUT))
print('paragraphs=%d tables=%d figures=%d' % (len(doc.paragraphs), len(doc.tables), len(doc.inline_shapes)))
