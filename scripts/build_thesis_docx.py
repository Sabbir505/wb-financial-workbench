import os, re
from pathlib import Path
from docx import Document
from docx.shared import Pt, Cm
from docx.enum.text import WD_ALIGN_PARAGRAPH, WD_TAB_ALIGNMENT
from docx.enum.table import WD_TABLE_ALIGNMENT
from docx.oxml.ns import qn
from docx.oxml import OxmlElement

SRC = Path(r'D:\projects\thesis\chapters')
SHOTS = Path(r'D:\projects\thesis\workbench\screenshots')
FIG = Path(r'D:\artifect\gallery\figures')
# Verified by cargo test --offline -j 1 on 2026-12-07; update with README and THESIS_STATE.
TEST_COUNT = 188
SNAPSHOT_TEST_COUNT = 182
SNAPSHOT_COMMIT = '4c578cd'

CITE = [
    ('Stolfo et al.', 1), ('Li et al.', 2), ('Trautmann et al.', 3),
    ('Sivakumar and Moosavi', 4), ('Sivakumar', 4), ('Rahman', 5), ('Zhu et al.', 6),
    ('Rosbach et al.', 7), ('Solans et al.', 8), ('Tian et al.', 9),
    ('Yang et al.', 10), ('Mishra and Anil', 11), ('Mishra', 11),
    ('Hevner et al.', 12), ('Peffers et al.', 13), ('Haas et al.', 14),
]
LINK = re.compile(r'\[([^\]]+)\]\(([^)]+)\)')
TAG = re.compile(r'\s*`?\[[A-Za-z0-9_()\-\./]+\.(?:md|rs|json|py):[0-9\-]+\]`?')

def cite_num(text):
    for name, n in CITE:
        if name in text:
            return '[%d]' % n
    return ''

def clean(s):
    def link_sub(m):
        n = cite_num(m.group(1))
        return n if n else m.group(1)
    s = LINK.sub(link_sub, s)
    s = TAG.sub('', s)
    # Removing a run of path-and-line tags can leave orphan commas ("badge.,,, The modal").
    # Collapse those before citation conversion; ordinary list commas are unaffected.
    s = re.sub(r'(?:,\s*){2,}', ', ', s)
    s = re.sub(r'\.\s*,', '.', s)
    s = re.sub(r'\s+,\s*', ' ', s)
    s = re.sub(r',\s*$', '', s)
    for name, n in CITE:
        s = re.sub(re.escape(name) + r'\s*\(\d{4}\)', name + ' [%d]' % n, s)
    s = s.replace('**', '').replace('`', '')
    s = re.sub(r'\s{2,}', ' ', s).strip()
    return s

def parse_md(name):
    blocks = []
    lines = (SRC / name).read_text(encoding='utf-8-sig').splitlines()
    i = 0
    while i < len(lines):
        ln = lines[i].rstrip()
        if not ln.strip():
            i += 1
            continue
        if ln.lstrip().startswith('```'):
            i += 1
            while i < len(lines) and not lines[i].lstrip().startswith('```'):
                i += 1
            i += 1
            continue
        if ln.startswith('|') and i + 1 < len(lines) and re.fullmatch(r'\|[\s:\-|]+\|', lines[i + 1]):
            header = [c.strip() for c in ln.strip('|').split('|')]
            i += 2
            rows = []
            while i < len(lines) and lines[i].lstrip().startswith('|'):
                rows.append([c.strip() for c in lines[i].strip().strip('|').split('|')])
                i += 1
            blocks.append(('table', (header, rows)))
            continue
        if ln.startswith('### '):
            blocks.append(('h3', clean(ln[4:])))
        elif ln.startswith('## '):
            blocks.append(('h2', clean(ln[3:])))
        elif ln.startswith('# '):
            blocks.append(('h1', clean(ln[2:])))
        elif ln.startswith('- '):
            blocks.append(('bullet', clean(ln[2:])))
        elif re.match(r'^\d+\. ', ln):
            blocks.append(('number', clean(re.sub(r'^\d+\. ', '', ln))))
        else:
            blocks.append(('para', clean(ln)))
        i += 1
    return blocks

def renumber(blocks, chapter, h2_start=1):
    n = h2_start - 1
    sub = 0
    out = []
    for kind, val in blocks:
        if kind == 'h2':
            n += 1
            sub = 0
            out.append((kind, re.sub(r'^\d+(\.\d+)*\s*', '%d.%d ' % (chapter, n), val)))
        elif kind == 'h3':
            sub += 1
            out.append((kind, re.sub(r'^\d+(\.\d+)*\s*', '%d.%d.%d ' % (chapter, n, sub), val)))
        elif kind == 'h1':
            continue
        else:
            out.append((kind, val))
    return out

def drop_section(blocks, title):
    out, skip = [], False
    for kind, val in blocks:
        if kind in ('h1', 'h2', 'h3') and val.lower().startswith(title.lower()):
            skip = True
            continue
        if skip and kind in ('h1', 'h2'):
            skip = False
        if not skip:
            out.append((kind, val))
    return out

def section_blocks(blocks, keys):
    """Keep each named section heading together with the prose that follows it."""
    out, keep = [], False
    for kind, val in blocks:
        if kind == 'h2':
            keep = any(key in val for key in keys)
        if keep:
            out.append((kind, val))
    return out

doc = Document()
sec = doc.sections[0]
sec.page_width, sec.page_height = Cm(21.0), Cm(29.7)
sec.left_margin = sec.right_margin = Cm(2.5)
sec.top_margin = sec.bottom_margin = Cm(2.5)

def set_style_font(style, size, bold, ea, asc):
    style.font.name = asc
    style.font.size = Pt(size)
    style.font.bold = bold
    rf = style.element.get_or_add_rPr().get_or_add_rFonts()
    rf.set(qn('w:ascii'), asc); rf.set(qn('w:hAnsi'), asc); rf.set(qn('w:eastAsia'), ea)

set_style_font(doc.styles['Normal'], 10.5, False, 'SimSun', 'Times New Roman')
doc.styles['Normal'].paragraph_format.space_after = Pt(6)
for nm, sz in [('Heading 1', 16), ('Heading 2', 13), ('Heading 3', 11)]:
    st = doc.styles[nm]
    set_style_font(st, sz, True, 'Microsoft YaHei', 'Times New Roman')
    st.paragraph_format.space_before = Pt(14 if nm == 'Heading 1' else 10)
    st.paragraph_format.space_after = Pt(6)
    st.paragraph_format.keep_with_next = True

def sf(run, bold=False, size=None, ea='SimSun'):
    run.font.name = 'Times New Roman'
    rf = run._element.get_or_add_rPr().get_or_add_rFonts()
    rf.set(qn('w:ascii'), 'Times New Roman'); rf.set(qn('w:hAnsi'), 'Times New Roman'); rf.set(qn('w:eastAsia'), ea)
    if bold: run.bold = True
    if size: run.font.size = Pt(size)
    return run

def add_table(header, rows, widths=None):
    t = doc.add_table(rows=1, cols=len(header))
    t.style = 'Table Grid'
    t.alignment = WD_TABLE_ALIGNMENT.CENTER
    for j, c in enumerate(header):
        sf(t.rows[0].cells[j].paragraphs[0].add_run(c), bold=True, size=9)
    for row in rows:
        cells = t.add_row().cells
        for j, c in enumerate(row[:len(header)]):
            sf(cells[j].paragraphs[0].add_run(c), size=9)
    doc.add_paragraph()

def render(blocks, hooks=None):
    hooks = hooks or {}
    for kind, val in blocks:
        if kind == 'h1':
            doc.add_page_break()
            doc.add_heading(val, level=1)
        elif kind == 'h2':
            doc.add_heading(val, level=2)
            if val in hooks:
                figure(*hooks[val])
        elif kind == 'h3':
            doc.add_heading(val, level=3)
        elif kind == 'table':
            add_table(*val)
        elif kind == 'formula':
            p = doc.add_paragraph()
            p.paragraph_format.space_before = Pt(6)
            p.paragraph_format.space_after = Pt(6)
            p.paragraph_format.keep_together = True
            p.paragraph_format.tab_stops.add_tab_stop(Cm(16.0), WD_TAB_ALIGNMENT.RIGHT)
            sf(p.add_run(val[0]))
            sf(p.add_run('\t(' + val[1] + ')'))
        elif kind == 'figure':
            figure(*val)
        elif kind == 'bullet':
            sf(doc.add_paragraph(style='List Bullet').add_run(val))
        elif kind == 'number':
            sf(doc.add_paragraph(style='List Number').add_run(val))
        else:
            sf(doc.add_paragraph().add_run(val))

def figure(path, caption):
    if not path.exists():
        return
    p = doc.add_paragraph()
    p.alignment = WD_ALIGN_PARAGRAPH.CENTER
    p.add_run().add_picture(str(path), width=Cm(14.5))
    c = doc.add_paragraph()
    c.alignment = WD_ALIGN_PARAGRAPH.CENTER
    sf(c.add_run(caption), size=9)

def add_toc():
    doc.add_heading('Contents', level=1)
    p = doc.add_paragraph()
    r = p.add_run()
    b = OxmlElement('w:fldChar'); b.set(qn('w:fldCharType'), 'begin'); r._r.append(b)
    ins = OxmlElement('w:instrText'); ins.set(qn('xml:space'), 'preserve')
    ins.text = 'TOC \\o "1-3" \\h \\z \\u'; r._r.append(ins)
    sep = OxmlElement('w:fldChar'); sep.set(qn('w:fldCharType'), 'separate'); r._r.append(sep)
    t = OxmlElement('w:t'); t.text = 'Right-click and choose Update Field to build the contents with page numbers.'; r._r.append(t)
    e = OxmlElement('w:fldChar'); e.set(qn('w:fldCharType'), 'end'); r._r.append(e)

# ---------- front matter ----------
p = doc.add_paragraph(); p.alignment = WD_ALIGN_PARAGRAPH.CENTER
sf(p.add_run('\n\nNANJING UNIVERSITY OF POSTS AND TELECOMMUNICATIONS'), bold=True, size=12, ea='Microsoft YaHei')
p = doc.add_paragraph(); p.alignment = WD_ALIGN_PARAGRAPH.CENTER
sf(p.add_run('Graduation Project (Thesis)'), bold=True, size=14, ea='Microsoft YaHei')
p = doc.add_paragraph(); p.alignment = WD_ALIGN_PARAGRAPH.CENTER
sf(p.add_run('\nDesign and Implementation of a Local AI Workbench\nDriven by Financial Report Events'), bold=True, size=18, ea='Microsoft YaHei')
for label, value in [
    ('Student Number', 'F23040217'), ('Student’s Major', 'Computer Science and Technology'),
    ('Student Name', 'Sabbir Hossain'), ('Supervisor', '____________________'),
    ('Supervisor’s College', 'School of Computer Science'), ('Date', '____________________')]:
    p = doc.add_paragraph(); p.alignment = WD_ALIGN_PARAGRAPH.CENTER
    sf(p.add_run('%s: %s' % (label, value)), size=11)
doc.add_page_break()

doc.add_heading('毕业设计（论文）原创性声明 / Originality Declaration', level=1)
sf(doc.add_paragraph().add_run(
    '本人郑重声明：所提交的毕业设计（论文），是本人在导师指导下，独立进行研究工作所取得的成果。'
    '除文中已注明引用的内容外，本毕业设计（论文）不包含任何其他个人或集体已经发表或撰写过的作品成果。'
    '对本研究做出过重要贡献的个人和集体，均已在文中以明确方式标明并表示了谢意。'))
sf(doc.add_paragraph().add_run(
    'I hereby solemnly declare that the submitted graduation project (thesis) is the outcome of my own '
    'research work under the guidance of my supervisor. Except for the content quoted in the text, this '
    'thesis does not contain any research findings written or published by other individuals or teams. '
    'All the contributions of the research from the individuals or teams worked with have been clearly '
    'stated and acknowledged.'))
sf(doc.add_paragraph().add_run('Author’s signature: ________________      Date: ________________'))
doc.add_page_break()

doc.add_heading('ABSTRACT', level=1)
for txt in [
    'A language model can write a financial research brief in which a copied number and a model-computed number are typographically identical. '
    'A reviewer signs the brief without a reliable way to tell which figures trace to the announcement and which do not. '
    'This thesis designs and implements a Windows desktop workbench that places a deterministic numeric traceability check between brief generation and human approval.',
    'The artifact is a Rust and GPUI application with four crates. The checker extracts every number from the INFERENCE section, builds an evidence set from deterministic metrics and announcement excerpts, and requires each number to match within a 1% relative tolerance with a 0.02 percentage-point floor. '
    'Differences and computed ratios never count as evidence. An advisory binding verdict checks account, period, scope and unit, and a separate metadata verdict checks the direct versus transmission frame. '
    'The review loop carries a task from webhook notification through flagging, approve or approve-as-revised with a live diff, idempotent MCP submission, a local JSONL audit record and a preserved prior version.',
    'Evaluation uses a 49-case planted-oracle regression suite, 16 frozen written briefs with 141 numeric claims, five blind language-model adjudicators, an LLM reviewer on/off simulation, a queue-ordering simulation and a six-scenario replay. '
    'The checker passes the planted suite with 14 true flags, zero false blocks and zero misses; value agreement with the adjudicators is 141 of 141. '
    'No human reviewer study was run, so the effect of the flag on human detection and review time remains unmeasured. '
    'The thesis claims deterministic traceability at the review boundary, not financial correctness or improved human accuracy.']:
    p = doc.add_paragraph(); p.paragraph_format.first_line_indent = Cm(0.7)
    sf(p.add_run(txt))
sf(doc.add_paragraph().add_run('Keywords: financial report events, numeric traceability, deterministic guardrail, human-in-the-loop review, local audit, design science research'))
doc.add_page_break()
add_toc()
doc.add_page_break()

doc.add_heading('List of Figures', level=1)
fig_list = [
    'Fig. 1.1 Interface channels used by the workbench.',
    'Fig. 1.2 Workbench boundary and review flow.',
    'Fig. 1.3 Three design invariants.',
    'Fig. 4.1 Entity model consumed by the workbench.',
    'Fig. 4.2 Relations recorded between entities.',
    'Fig. 4.3 Workspace architecture and contract channels.',
    'Fig. 4.4 Review state machine with idempotent submission and local audit.',
    'Fig. 4.5 Deterministic importance by urgency queue.',
    'Fig. 4.6 Deterministic numeric traceability pipeline.',
    'Fig. 4.7 Hash-chained append-only audit record.',
    'Fig. 5.1 Review inbox with status filters and queue rows.',
    'Fig. 5.2 Brief detail with the four sections, cutoff badge and guardrail annotation.',
    'Fig. 5.3 Review modal with the live diff used by approve-as-revised.',
    'Fig. 5.4 Audit view showing the local hash-chain status.',
    'Fig. 5.5 Brief library over the I2 vault.',
    'Fig. 5.6 English interface state.',
    'Fig. 5.7 Chinese interface state with CJK input support.',
    'Fig. 5.8 Post-review state with the audit record written.',
]
for item in fig_list:
    sf(doc.add_paragraph().add_run(item), size=10)
doc.add_page_break()

doc.add_heading('List of Tables', level=1)
for item in [
    'Table 3.1 Hevner guideline conformance.',
    'Table 3.2 Peffers activity mapping.',
    'Table 5.1 Guardrail on/off baseline, pooled across two reviewers.',
    'Table 5.2 Queue ordering measurement.',
    'Table 5.3 Functional test scenarios.',
    'Table 5.4 Seed violation cases.',
    'Table 5.5 Mutant detection by error class.',
    'Table 5.6 Summary of results.',
]:
    sf(doc.add_paragraph().add_run(item), size=10)
sf(doc.add_paragraph().add_run('The functional and non-functional requirement tables in Chapters 3 and 5 are placed inline at the point where they are discussed.'), size=9)
doc.add_page_break()

# ---------- chapter 1 ----------
ch1 = [('h1', 'Chapter 1 Introduction')] + renumber(parse_md('01-introduction.md'), 1)
ch1_hooks = {
    '1.3 Reading the labels used in this thesis': (FIG / 'fig-ch1-channels.png', 'Fig. 1.1 Interface channels used by the workbench.'),
    '1.4 Workbench boundary': (FIG / 'fig-ch1-boundary.png', 'Fig. 1.2 Workbench boundary and review flow.'),
    '1.5 Artifact and invariants': (FIG / 'fig-ch1-invariants.png', 'Fig. 1.3 Three design invariants.'),
}
render(ch1, ch1_hooks)

# ---------- chapter 2 ----------
render([('h1', 'Chapter 2 Literature Review')] + renumber(drop_section(parse_md('02-related-work.md'), 'References'), 2))

# ---------- chapter 3 ----------
ch3 = [('h1', 'Chapter 3 Requirement Analysis')]
ch3 += renumber([
    ('h2', '3.1 Overview'),
    ('para', 'The thesis owns the Local AI Workbench for Financial Reports. The workbench consumes brief text and frozen evidence over the I1 to I9 contract. '
             'The requirements below convert the opening proposal and the acceptance criteria into a specification for the workbench only.'),
    ('para', 'A requirement is recorded only when it can be tied to an observable behaviour and a check. The entity store, source extraction and writing model lie outside this thesis. The workbench starts from the brief and its frozen evidence, and every requirement below is checked against that boundary.'),
    ('h2', '3.2 Functional requirements'),
    ('para', 'The function list fixes twelve functions, F1 through F12. Four further requirements describe the contract channels and offline reproduction.'),
    ('para', 'Each functional requirement names a capability a reviewer or the local service can observe: a screen, a stored file, an HTTP response or a state transition. The source column points to the document that fixed the requirement, not to the code that later satisfied it. This separation keeps the specification stable when an implementation detail changes.'),
    ('table', (['ID', 'Requirement', 'Source'], [
        ['FR1', 'Browse and full-text search briefs stored in the I2 vault', 'F1'],
        ['FR2', 'Render the four sections FACT, CALCULATION, INFERENCE and CHECK with frontmatter', 'F2'],
        ['FR3', 'Show a data-cutoff and source-version badge that turns amber after three days', 'F3'],
        ['FR4', 'Red-flag every number in INFERENCE that has no evidence match, with a source tooltip', 'F4'],
        ['FR5', 'Provide a review inbox with status and company filters and three verdicts', 'F5'],
        ['FR6', 'Support approve-as-revised with a live diff, a version bump and an untouched original', 'F6'],
        ['FR7', 'Keep a local-first review log with JSON export', 'F7'],
        ['FR8', 'Call the research service through one MCP channel with approval policy and structured errors', 'F8'],
        ['FR9', 'Turn an I1 webhook notification into a persistent reminder', 'F9'],
        ['FR10', 'Show an unavailable state when the research service cannot be reached', 'F10'],
        ['FR11', 'Drill from a brief number to the announcement excerpt, metrics and evidence pack', 'F11'],
        ['FR12', 'Order the pending queue into a P1 to P4 importance by urgency quadrant', 'F12'],
        ['FR13', 'Accept the I2 vault file contract for briefs and versions', 'Contract v3'],
        ['FR14', 'Expose the I3 MCP review tools including idempotent submit_review', 'Contract v3'],
        ['FR15', 'Consume read-only REST endpoints for announcements, metrics and evidence', 'Contract v3'],
        ['FR16', 'Reproduce the event to audit loop offline against the mock service and frozen fixtures', 'Acceptance'],
    ])),
    ('h2', '3.3 Non-functional requirements'),
    ('para', 'The non-functional requirements constrain how the functions behave rather than which functions exist. They come from three sources: the acceptance wording, the privacy and offline demands of a review desk, and the scope decisions recorded during development. A quality that cannot be checked from a repository, such as a claim about reduced reviewer workload, is not listed here.'),
    ('table', (['ID', 'Requirement', 'Basis'], [
        ['NFR1', 'The guardrail is deterministic and contains no LLM', 'Central claim [6]'],
        ['NFR2', 'Zero false blocks on clean text and at least 90% recall on planted violations', 'Acceptance'],
        ['NFR3', 'The event to audit loop is reproducible from a tagged commit and frozen inputs', 'Acceptance'],
        ['NFR4', 'Review evidence and decision history stay available when the service is down', 'Local-first [14]'],
        ['NFR5', 'The application is Windows native in Rust and GPUI', 'Proposal'],
        ['NFR6', 'The interface is bilingual in English and Chinese with full CJK input', 'Bilingual requirement'],
        ['NFR7', 'Submission is idempotent and conflicts return 409', 'Contract v3'],
        ['NFR8', 'Every revision preserves the prior brief version', 'F6'],
        ['NFR9', 'The checker runs offline against the same input with the same output', 'Central claim'],
        ['NFR10', 'Advisory layers never change numeric acceptance', 'Concept anchor'],
        ['NFR11', 'The fixture set is derived from public announcements', 'Proposal'],
        ['NFR12', 'The system is evaluated without human subjects', 'Ethical position'],
    ])),
    ('h2', '3.4 Acceptance criteria'),
    ('para', 'A mechanical criterion is fixed in the development specification: the guardrail intercepts at least 90% of invented numbers with zero false blocks on clean text, all F1 to F12 functions are covered, and the event to audit loop is reproducible offline [THESIS_CONCEPT.md:106-115]. '
             'The proposal also specifies three comparisons: guardrail on against off on labelled samples, quadrant ordering against FIFO, and replay of six scenarios.'),
    ('para', 'Two targets remain unmet. The sample has 16 LLM-written briefs instead of 50 to 100 human-labelled briefs, and the on/off comparison used LLM reviewers instead of people. Chapter 5 reports the measurements and their limits.'),
    ('h2', '3.5 Design science conformance'),
    ('para', 'The work follows the design science pattern of Hevner et al. [12] and the six activities of Peffers et al. [13]. Table 3.1 maps the seven guidelines; Table 3.2 maps the activities.'),
    ('para', 'The tables show which guidelines the work addresses and where it falls short. Evaluation without human subjects cannot speak to the effect of a flag on human judgement.'),
    ('table', (['Guideline', 'Where addressed', 'Status'], [
        ['G1 Design as an artifact', 'Chapter 4', 'Addressed'],
        ['G2 Problem relevance', 'Chapter 1', 'Addressed'],
        ['G3 Design evaluation', 'Chapter 5', 'Partial: no human subjects'],
        ['G4 Research contribution', 'Chapter 2.7', 'Addressed'],
        ['G5 Research rigor', 'Chapters 3 and 5', 'Addressed'],
        ['G6 Design as a search process', 'Chapter 4', 'Addressed'],
        ['G7 Communication of research', 'This thesis', 'Presented in this document'],
    ])),
    ('table', (['Activity', 'Where addressed', 'Status'], [
        ['A1 Problem identification', 'Chapter 1', 'Addressed'],
        ['A2 Objectives', 'Chapter 3', 'Addressed'],
        ['A3 Design and development', 'Chapter 4', 'Addressed'],
        ['A4 Demonstration', 'Chapter 4.9', 'Addressed'],
        ['A5 Evaluation', 'Chapter 5', 'Measured on a pilot sample'],
        ['A6 Communication', 'This thesis', 'Presented in this document'],
    ])),
    ('h2', '3.6 Summary'),
    ('para', 'The specification covers sixteen functional and twelve non-functional requirements. The acceptance criterion is mechanical where it can be measured, and the gaps in sample size and human subjects are recorded rather than hidden.'),
], 3)
render(ch3)

# ---------- chapter 4 ----------
ch4 = [('h1', 'Chapter 4 System Design and Implementation')]
ch4 += renumber(parse_md('04-knowledge-model.md'), 4, h2_start=1)
impl = renumber(parse_md('05-implementation.md'), 4, h2_start=8)
ch4 += impl
meth = parse_md('03-method.md')
guard = section_blocks(meth, ['3.5 Guardrail procedure', '3.6 Data and instruments', '3.11 Worked demonstration'])
ch4 += renumber(guard, 4, h2_start=17)
ch4.append(('h2', '4.20 Formal specification of numeric traceability'))
ch4.append(('para', 'The earlier sections describe the components. This section states what the checker computes in notation, so the behaviour can be reasoned about independently of the Rust implementation. The symbols are defined once and reused in Chapter 5 when the metrics are reported.'))
eqs = [
    ('Let B = (FACT, CALCULATION, INFERENCE, CHECK) be one versioned brief; only INFERENCE is scanned.', 'The other sections supply context. They are never treated as model claims to be verified.'),
    ('E = scale variants of (Eₘ ∪ Eₐ), where Eₘ comes from deterministic metrics and Eₐ from the announcement excerpt; CALCULATION is excluded.', 'Evidence is built from tool output and the filing excerpt. A model-computed value cannot legitimise itself.'),
    ('T = τ(INFERENCE) = {t₁, …, tₙ}, after dates, URLs, identifiers and period labels are removed.', 'Tokenisation is the only place where text becomes a candidate claim.'),
    ('match(t, e) ⇔ |t − e| ≤ max(0.01·|e|, 0.02 pp), with the 0.02 pp floor applied only to percentages.', 'The relative term covers large values; the absolute floor covers small percentages. No language model takes part in this predicate.'),
    ('V(t) = pass ⇔ ∃ e ∈ E : match(t, e); otherwise V(t) = flag.', 'This is the value verdict. It is the only verdict that enters acceptance 4.2.'),
    ('F = {t ∈ T : V(t) = flag}; recall = |F ∩ L| / |L|; false blocks = |F ∩ C|.', 'L is the set of planted invented numbers and C the set of clean claims. Both are fixed before the checker runs.'),
    ('B(t) ∈ {Supported, ValueOnly, Mismatch, Unsupported} over metric, base metric, period, scope and unit.', 'Binding is advisory. A Mismatch never changes V and never blocks a brief.'),
    ('RNWA = |{t : V(t) = pass ∧ B(t) = Mismatch}| / |{t : V(t) = pass}|.', 'Right-number-wrong-account is reported separately from value agreement, following [6].'),
    ('M(task) ∈ {DirectConsistent, TransmissionDisclosed, TransmissionOpaque, MetadataConflict, Unknown} from subject, announcement company and arm.', 'The five metadata verdicts are the ones defined in Section 4.12.1. The metadata verdict checks who owns the figures. It is advisory and never enters numeric acceptance.'),
    ('important(t) ⇔ V(t) = flag; urgent(t) ⇔ now − last transition ≥ 24 h; P1 = (true, true), P2 = (true, false), P3 = (false, true), P4 = (false, false).', 'Importance comes from the checker, not from the service priority string; urgency comes from age.'),
    ('orderQuadrant(Q) sorts by (code(P), createdAt, taskId); orderFifo(Q) sorts by (createdAt, taskId).', 'The two orderings differ only in the first key, which makes the comparison interpretable.'),
    ('H₀ = 0⁶⁴; Hₖ = SHA256(Hₖ₋₁ ∥ ↵ ∥ canon(Rₖ \\ {hash})).', 'canon sorts object keys at every level, so the digest is stable across crate graphs; verification recomputes Hₖ for every record.'),
]
for k, (eq, note) in enumerate(eqs, 1):
    ch4.append(('formula', (eq, '4.%d' % k)))
    ch4.append(('para', note))
ch4.append(('para', 'The entity and relation diagrams describe the shapes the workbench reads and writes, not a graph database. There is no Neo4j instance and no embedded SQLite store in this repository. The relations are field references resolved in application code and paths addressed over the contract. Presenting them as diagrams makes that boundary explicit: the workbench uses these shapes directly and does not declare a graph database of its own.'))
ch4.append(('para', 'The same distinction runs through every design figure. The value verdict is deterministic and gates acceptance. Binding and metadata are advisory and explain the context of a number without changing the value decision. The human remains the only actor that approves a brief. Keeping these layers separate in both prose and diagrams prevents the reader from attributing a decision to a component that only annotates.'))
hooks = {
    '4.1 Entities': (FIG / 'fig-entities.png', 'Fig. 4.1 Entity model consumed by the workbench.'),
    '4.2 Relations': (FIG / 'fig-relations.png', 'Fig. 4.2 Relations recorded between entities.'),
    '4.8 Workspace layout': (FIG / 'fig-architecture.png', 'Fig. 4.3 Workspace architecture and contract channels.'),
    '4.9 Closed loop': (FIG / 'fig-review-state.png', 'Fig. 4.4 Review state machine with idempotent submission and local audit.'),
    '4.10 Function coverage': (FIG / 'fig-quadrant.png', 'Fig. 4.5 Deterministic importance by urgency queue.'),
    '4.11 Guardrail': (FIG / 'fig-traceability-pipeline.png', 'Fig. 4.6 Deterministic numeric traceability pipeline.'),
    '4.13 Vault and versions': (FIG / 'fig-audit-chain.png', 'Fig. 4.7 Hash-chained append-only audit record.'),
}
render(ch4, hooks)

# ---------- chapter 5 ----------
# The result sections are generated from chapters/06-evaluation.md. This keeps
# the DOCX tied to the current chapter source; only the review setup, two
# supplementary tables, the interface walkthrough and the reproducibility
# statement are maintained here because they carry embedded figures.
ch5 = [('h1', 'Chapter 5 Testing and Evaluation')]
ch5.append(('h2', '5.1 Overview'))
ch5.append(('para', 'This chapter reports the test suite, the planted-oracle result, the frozen-brief result, the two comparative experiments, the six-scenario replay and the limits of the evaluation.'))
ch5.append(('para', 'The order of the sections follows the strength of the evidence. Functional testing establishes that the loop runs. The planted oracle establishes that the checker detects the violations it was built to detect, without flagging clean controls. The frozen briefs then test the same checker against text written by a language model. The comparisons and replay come last because they answer narrower questions about ordering and state transitions.'))
ch5.append(('h2', '5.2 Experimental environment'))
ch5.append(('para', ('The artifact is a Rust workspace built and tested with cargo test --offline -j 1. '
                     'The full suite passes with %d tests in the current tree; the earlier snapshot at commit %s passed %d tests, and the evaluation freeze is tag thesis-eval-v1 at commit 3713ea6 '
                     '[THESIS_STATE.md:44-52]. ' % (TEST_COUNT, SNAPSHOT_COMMIT, SNAPSHOT_TEST_COUNT))
                    + 'The research service is the local mock wb-mock over HTTP on port 8020, driven by frozen fixtures and the corpus of 66 Chinese briefs, 66 translations and 66 frozen inputs. '
                      'The hardware profile was not recorded in the repository, so no hardware claim is made here.'))
ch5.append(('para', 'The absence of a recorded hardware profile is stated deliberately. A timing number without the machine that produced it invites comparison with systems measured on different hardware. The queue experiment therefore reports a declared service-time assumption rather than a benchmark, and the functional tests report outcomes rather than speed.'))
ch5.append(('h2', '5.3 Testing strategy'))
ch5.append(('para', 'Testing combines unit tests, integration tests, HTTP end-to-end tests and a UI self-check. '
                    'The planted oracle is a deterministic regression suite; the frozen briefs supply a sample of model output. '
                    'Five blind language-model adjudicators labelled 141 claims without checker access. '
                    'No human reviewer was recruited and no ethics approval was sought.'))
ch5.append(('para', 'A planted case and a real brief answer different questions. The planted oracle can measure recall because the labels are known by construction; its weakness is that the same person wrote the violations and the checker. The frozen briefs remove that circularity on the input side, but their labels still come from language models. Neither source supports a claim about human reviewers, and the thesis keeps those two registers separate.'))

def insert_after(blocks, heading, extra):
    out = []
    for block in blocks:
        out.append(block)
        if block[0] == 'h2' and block[1].startswith(heading):
            out.extend(extra)
    return out

src5 = renumber(parse_md('06-evaluation.md'), 5, h2_start=4)
src5 = insert_after(src5, '5.9 Experiment 2.4b', [
    ('para', 'Table 5.2 restates the queue-ordering measurement as a direct comparison.'),
    ('table', (['Measure', 'FIFO', 'Quadrant cut'], [
        ['Flagged simulated cycle', '34.00 s', '18.00 s'],
        ['Overall mean cost', '25.00 s', '25.80 s'],
    ])),
])
src5 = insert_after(src5, '5.10 Experiment 2.4c', [
    ('para', 'Tables 5.3 and 5.4 record the functional cases behind the replay. Each scenario ran against a fresh mock service over real HTTP.'),
    ('table', (['ID', 'Objective', 'Preconditions', 'Steps', 'Expected result', 'Actual result'], [
        ['TC-1', 'Normal review completes', 'Fresh mock with a waiting task', 'Open task, approve, submit', 'WAITING_REVIEW to SUCCEEDED receipt', 'Observed WAITING_REVIEW to SUCCEEDED, PASS'],
        ['TC-2', 'Duplicate replay is idempotent', 'Task already SUCCEEDED', 'Replay identical key; then use a new key', 'Identical receipt; new key returns 409', 'same_receipt=true, conflict=true, PASS'],
        ['TC-3', 'Correction preserves the original', 'Task with a flagged number', 'Approve-as-revised with clean text', 'v2 receipt, v1 preserved, no flags', 'version=2, v1_preserved=true, flags=[], PASS'],
        ['TC-4', 'Missing data is not reviewable', 'Task in WAITING_DATA', 'Open task and attempt review', 'Loaded, not reviewable, review returns 409', 'status=WAITING_DATA, conflict=true, PASS'],
        ['TC-5', 'Out-of-scope task is not reviewable', 'Task in IGNORED', 'Open task and attempt review', 'Loaded, not reviewable, review returns 409', 'status=IGNORED, conflict=true, PASS'],
        ['TC-6', 'Injected numeric error is flagged', 'Brief with a model-computed difference', 'Open detail and run the guardrail', '1652万 difference flagged', 'flagged tokens -127.02 and 1652, PASS'],
    ])),
    ('table', (['ID', 'Case', 'Expected', 'Actual', 'Result'], [
        ['TC-7', '斯迪克 1652万 subtraction', 'Red flag', 'Flagged 0.1652', 'PASS'],
        ['TC-8', '永冠新材 2460万 subtraction', 'Red flag', 'Flagged 0.246', 'PASS'],
        ['TC-9', 'Corrected rewrite quoting announcement numbers', 'Clean', 'No value flag', 'PASS'],
    ])),
])
ch5 += src5
ch5.append(('para', 'The checker passes the planted oracle with zero false blocks, agrees with model adjudicators on 141 value labels, and the closed loop replays six scenarios. The effect of the flag on human review remains unmeasured.'))
ch5.append(('para', 'Taken together the results support the mechanical part of the claim. A deterministic checker can be placed between model output and human approval, can be kept independent of the model that wrote the brief, and can be evaluated against both planted and frozen-brief data. They do not support a claim that the workbench improves human decisions, because no human condition was run.'))
ch5.append(('h2', '5.14 Interface walkthrough'))
ch5.append(('para', 'The figures below show the surfaces a reviewer uses in the running application. Window chrome has been removed from each capture. A short note under each figure explains what that surface does. These are interface evidence for the walkthrough, not measurement results; the evaluation results are reported in the sections above.'))
for image_name, caption, note in [
    ('fig-ui-inbox.png', 'Fig. 5.1 Review inbox with status filters and queue rows.',
     'The inbox lists waiting, approved, failed and rejected tasks. Status and company filters narrow the queue, and each row shows the company, period, priority and timestamp.'),
    ('fig-ui-detail.png', 'Fig. 5.2 Brief detail with the four sections, cutoff badge and guardrail annotation.',
     'The detail view shows FACT, CALCULATION, INFERENCE and CHECK. The cutoff badge and source-version label show how old the evidence is, and the guardrail underlines the number with no evidence match.'),
    ('fig-ui-review-modal.png', 'Fig. 5.3 Review modal with the live diff used by approve-as-revised.',
     'The modal offers approve, reject and approve-as-revised. The live diff shows which sentences and figures changed, and the original v1 brief remains in the vault.'),
    ('fig-ui-audit.png', 'Fig. 5.4 Audit view showing the local hash-chain status.',
     'The audit view lists locally saved reviews and shows whether the hash chain is intact. Each record carries the verdict, reviewer, service receipt and flag tokens, and the log can be exported as JSON.'),
    ('fig-ui-library.png', 'Fig. 5.5 Brief library over the I2 vault.',
     'The library searches the I2 vault across all briefs. A reviewer can find an earlier case by company, task id or text before opening a new task.'),
    ('fig-ui-english.png', 'Fig. 5.6 English interface state.',
     'The English state uses the same layout and the same review data. One keystroke switches the labels without changing a verdict.'),
    ('fig-ui-chinese.png', 'Fig. 5.7 Chinese interface state with CJK input support.',
     'The Chinese state uses the same layout with Chinese labels and CJK input. Review comments can be typed directly into the form.'),
    ('fig-ui-after.png', 'Fig. 5.8 Post-review state with the audit record written.',
     'After submission the queue shows the reviewed task with its new state and the receipt from the service. The local audit record remains available if the service is later down.'),
]:
    ch5.append(('figure', (FIG / image_name, caption)))
    ch5.append(('para', note))
ch5.append(('h2', '5.15 Reproducibility and research design'))
ch5.append(('para', 'The data come from the frozen corpus of 66 Chinese briefs, 66 English reading translations and 66 frozen input files. Sixteen briefs contain LLM-written INFERENCE sections; fifty are explicit-blank outputs and contribute no numeric claims. There is no train, validation or test split because the checker is not trained. The scorer reads INFERENCE only and builds its evidence set from the frozen inputs, excluding the brief’s own CALCULATION section.'))
ch5.append(('para', 'The baselines are chosen for the task rather than for convenience. A set-membership validator supplies a rule-based comparator. Two LLM reviewers with flags hidden and two with flags visible supply an on/off condition; this is a reviewer simulation, not a human baseline. FIFO supplies the control for the quadrant-ordering comparison. Metrics are recall on planted violations, false blocks on clean claims, checker-adjudicator agreement, right-number-wrong-account rate and advisory coverage.'))
ch5.append(('para', 'The evaluation is tied to a fixed commit. The frozen tag is thesis-eval-v1 at 3713ea6; the planted oracle and replay harness are checked in under workbench/eval. Dependency versions are pinned in workbench/Cargo.lock, including sha2 0.10 for the audit hash. The build runs offline with cargo test --offline -j 1. Hardware details were not recorded in the repository, so no hardware-dependent result is claimed. No human participants were recruited and no ethics approval was sought.'))
render(ch5)

# ---------- conclusion ----------
concl = parse_md('08-conclusion.md')
out = [('h1', 'Conclusion')]
for kind, val in concl:
    if kind == 'h1':
        continue
    if kind == 'h2':
        continue
    out.append((kind, val))
render(out)

# ---------- acknowledgments ----------
doc.add_heading('Acknowledgments', level=1)
sf(doc.add_paragraph().add_run('The author thanks the supervisor for guidance on the research question and for the scope discussions that kept this thesis centred on the workbench. Questions about the review boundary and the evaluation design sharpened both the artifact and its limits. The author is responsible for the implementation, the measurements and the text of this thesis.'))

# ---------- references ----------
refs = [
    'Stolfo, A. et al. Groundedness in Retrieval-augmented Long-form Generation: An Empirical Study[C]. NAACL 2024 Findings. https://arxiv.org/abs/2404.07060',
    'Li, D. et al. A Survey of Large Language Models Attribution[J]. arXiv preprint, 2023. https://arxiv.org/abs/2311.03731',
    'Trautmann, D. et al. Measuring the Groundedness of Legal Question-Answering Systems[C]. NLLP at EMNLP 2024. https://arxiv.org/abs/2410.08764',
    'Sivakumar, J. A., Moosavi, N. S. FERMAT: An Alternative to Accuracy for Numerical Reasoning[C]. ACL 2023. https://arxiv.org/abs/2305.17491',
    'Rahman, R. Large Language Models in Numberland: A Quick Test of Their Numerical Reasoning Abilities[J]. arXiv preprint, 2025. https://arxiv.org/abs/2504.00226',
    'Zhu, T., White, M., Liu, X., Liu, X.-Y. NumTrace: Auditing the Number Provenance of Financial Analyst Agents[J]. arXiv preprint, 2026. https://arxiv.org/abs/2610.34887',
    'Rosbach, E. et al. Automation Bias in AI-Assisted Medical Decision-Making under Time Pressure in Computational Pathology[J]. arXiv preprint, 2024. https://arxiv.org/abs/2411.00998',
    'Solans, D. et al. Human Response to an AI-Based Decision Support System: A User Study on the Effects of Accuracy and Bias[J]. arXiv preprint, 2022. https://arxiv.org/abs/2203.15514',
    'Tian, Y.-E. et al. Template-Based Financial Report Generation in Agentic and Decomposed Information Retrieval[C]. SIGIR 2025 short paper. https://arxiv.org/abs/2504.14233',
    'Yang, X. et al. Evaluating Large Language Models on Financial Report Summarization: An Empirical Study[J]. arXiv preprint, 2024. https://arxiv.org/abs/2411.06852',
    'Mishra, A., Anil, A. Structure First, Reason Next: Enhancing a Large Language Model using Knowledge Graph for Numerical Reasoning in Financial Documents[J]. arXiv preprint, 2026. https://arxiv.org/abs/2601.07754',
    'Hevner, A. R., March, S. T., Park, J., Ram, S. Design Science in Information Systems Research[J]. MIS Quarterly, 2004, 28(1): 75-106.',
    'Peffers, K., Tuunanen, T., Rothenberger, M. A., Chatterjee, S. A Design Science Research Methodology for Information Systems Research[J]. Journal of Management Information Systems, 2007, 24(3): 45-77.',
    'Haas, J. et al. LoRe: A Programming Model for Verifiably Safe Local-First Software[J]. ACM TOPLAS, 2024, 46(1). https://arxiv.org/abs/2304.07133',
]
doc.add_heading('References', level=1)
for i, r in enumerate(refs, 1):
    sf(doc.add_paragraph().add_run('[%d] %s' % (i, r)), size=10)

doc.core_properties.title = 'Design and Implementation of a Local AI Workbench Driven by Financial Report Events'
doc.core_properties.author = 'Sabbir Hossain'
out = os.environ.get('RELAY_OUTPUT') or ''
if not out.lower().endswith('.docx'):
    out = r'D:\artifect\gallery\docs\WB-thesis-full-template.docx'
os.makedirs(os.path.dirname(out), exist_ok=True)
doc.save(out)
print('SAVED ' + out)
print('paragraphs=%d tables=%d figures=%d' % (len(doc.paragraphs), len(doc.tables), len(doc.inline_shapes)))
