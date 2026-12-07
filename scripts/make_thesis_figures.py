from pathlib import Path
import matplotlib
matplotlib.use('Agg')
import matplotlib.pyplot as plt
from matplotlib.patches import FancyBboxPatch, FancyArrowPatch, Rectangle
from PIL import Image

OUT = Path(r'D:\artifect\gallery\figures')
OUT.mkdir(parents=True, exist_ok=True)

INK = '#1f2933'
ACCENT = '#2f6f9f'
LIGHT = '#eef3f7'
WARN = '#b3541e'


def setup(figsize):
    fig, ax = plt.subplots(figsize=figsize)
    ax.set_xlim(0, 12)
    ax.set_ylim(0, 7)
    ax.axis('off')
    return fig, ax


def box(ax, x, y, w, h, text, fc=LIGHT, ec=ACCENT, fs=9):
    ax.add_patch(FancyBboxPatch((x, y), w, h, boxstyle='round,pad=0.08',
                                linewidth=1.2, edgecolor=ec, facecolor=fc))
    ax.text(x + w / 2, y + h / 2, text, ha='center', va='center',
            fontsize=fs, color=INK, linespacing=1.35)


def arrow(ax, x1, y1, x2, y2, label=None, color=ACCENT, dy=0.12):
    ax.add_patch(FancyArrowPatch((x1, y1), (x2, y2), arrowstyle='-|>',
                                 mutation_scale=12, linewidth=1.2, color=color))
    if label:
        ax.text((x1 + x2) / 2, (y1 + y2) / 2 + dy, label, ha='center',
                va='bottom', fontsize=8, color=color)


# Fig: interface channels explained in chapter 1
fig, ax = setup((12, 5.0))
ax.set_ylim(0, 7)
ax.text(6, 6.6, 'Interface channels used by the workbench',
        ha='center', fontsize=13, fontweight='bold', color=INK)
box(ax, 0.3, 4.0, 2.2, 1.4, 'Announcement\nevent', fs=9)
box(ax, 3.2, 4.0, 2.4, 1.4, 'I2 vault\nbrief + prior version', fs=9)
box(ax, 6.2, 4.0, 2.2, 1.4, 'I1 webhook\nnew-brief notice', fs=9)
box(ax, 9.0, 4.0, 2.6, 1.4, 'Workbench\nF1 to F12\nF4 numeric guardrail', fs=9)
box(ax, 6.2, 1.6, 2.2, 1.2, 'I3 review\nsubmit / state', fs=9)
arrow(ax, 2.5, 4.7, 3.2, 4.7, 'writes')
arrow(ax, 5.6, 4.7, 6.2, 4.7, 'I1')
arrow(ax, 8.4, 4.7, 9.0, 4.7, 'opens')
arrow(ax, 10.3, 4.0, 7.3, 2.8, 'I3')
ax.text(6, 0.8, 'I4 to I6 are read-only queries; I7 to I9 are listed but not used by this workbench.',
        ha='center', fontsize=8.5, color=INK)
fig.savefig(OUT / 'fig-ch1-channels.png', dpi=200, bbox_inches='tight', facecolor='#fffff8')
plt.close(fig)

# Fig: workbench boundary explained in chapter 1
fig, ax = setup((12, 5.2))
ax.text(6, 6.6, 'Workbench boundary', ha='center', fontsize=13, fontweight='bold', color=INK)
ax.add_patch(Rectangle((3.0, 1.2), 6.0, 4.2, facecolor='white', edgecolor=ACCENT, linewidth=1.2))
ax.text(6, 5.1, 'Workbench', ha='center', fontsize=10, color=INK)
box(ax, 0.3, 3.4, 2.2, 1.3, 'Brief text\nINFERENCE', fs=9)
box(ax, 0.3, 1.6, 2.2, 1.3, 'Frozen evidence\nmetrics + excerpt', fs=9)
box(ax, 3.5, 2.8, 2.3, 1.3, 'F4 guardrail\nred flags', fs=9)
box(ax, 6.4, 2.8, 2.3, 1.3, 'Human review\napprove / revise', fs=9)
box(ax, 9.4, 2.8, 2.2, 1.3, 'Decision + receipt\nlocal audit', fs=9)
arrow(ax, 2.5, 4.05, 3.5, 3.45, 'reads')
arrow(ax, 2.5, 2.25, 3.5, 3.2, 'checks')
arrow(ax, 5.8, 3.45, 6.4, 3.45, 'shows')
arrow(ax, 8.7, 3.45, 9.4, 3.45, 'records')
ax.text(6, 0.6, 'The workbench does not open the filing PDF or write the model narrative.',
        ha='center', fontsize=8.5, color=INK)
fig.savefig(OUT / 'fig-ch1-boundary.png', dpi=200, bbox_inches='tight', facecolor='#fffff8')
plt.close(fig)

# Fig: design invariants explained in chapter 1
fig, ax = setup((12, 4.8))
ax.text(6, 6.6, 'Three design invariants', ha='center', fontsize=13, fontweight='bold', color=INK)
box(ax, 0.3, 3.2, 3.2, 1.4, 'Every number\nhas an owner', fs=9)
box(ax, 4.4, 3.2, 3.2, 1.4, 'Every decision\nhas provenance', fs=9)
box(ax, 8.5, 3.2, 3.2, 1.4, 'Nothing\nis overwritten', fs=9)
box(ax, 4.4, 0.9, 3.2, 1.2, 'Reproducible\nreview record', fs=9)
arrow(ax, 1.9, 3.2, 5.4, 2.1, 'trace')
arrow(ax, 6.0, 3.2, 6.0, 2.1, 'record')
arrow(ax, 10.1, 3.2, 6.6, 2.1, 'version')
fig.savefig(OUT / 'fig-ch1-invariants.png', dpi=200, bbox_inches='tight', facecolor='#fffff8')
plt.close(fig)


# Fig 1: traceability pipeline
fig, ax = setup((12, 5.2))
ax.set_ylim(0, 7)
ax.text(6, 6.6, 'Deterministic numeric traceability check (F4)',
        ha='center', fontsize=13, fontweight='bold', color=INK)
box(ax, 0.3, 3.6, 2.1, 1.5, 'INFERENCE\nnumber tokens\nT = {t1, ... tn}', fs=9)
box(ax, 3.0, 4.4, 2.6, 1.3, 'Evidence numbers E\nmetrics + excerpt\nCALC excluded', fs=9)
box(ax, 3.0, 2.3, 2.6, 1.3, 'Match predicate\nm(t,e)', fs=9)
box(ax, 6.3, 3.6, 2.1, 1.5, 'Value verdict V\nflag or pass', fc='#fdecea', ec=WARN, fs=9)
box(ax, 9.0, 4.5, 2.6, 1.2, 'Binding verdict B\nadvisory', fs=9)
box(ax, 9.0, 2.4, 2.6, 1.2, 'Metadata verdict M\nadvisory', fs=9)
box(ax, 6.3, 0.9, 2.1, 0.9, 'Human decision', fc='#e8f3e9', ec='#2f7d4f', fs=9)
arrow(ax, 2.4, 4.35, 3.0, 3.0, 'tokens T')
arrow(ax, 4.3, 4.4, 4.3, 3.6, 'E', dy=0)
arrow(ax, 5.6, 2.95, 6.3, 4.1, 't vs E')
arrow(ax, 8.4, 4.35, 9.0, 5.1, 'V')
arrow(ax, 8.4, 3.85, 9.0, 3.0, 'V')
arrow(ax, 7.35, 3.6, 7.35, 1.8, 'V,B,M shown')
ax.text(6, 0.25, 'The model writes; the checker annotates; the human decides.',
        ha='center', fontsize=9, style='italic', color=INK)
fig.savefig(OUT / 'fig-traceability-pipeline.png', dpi=200, bbox_inches='tight', facecolor='#fffff8')
plt.close(fig)

# Fig 2: review state machine
fig, ax = setup((12, 5.6))
ax.text(6, 6.6, 'Review state machine and local audit (I3 / F7)',
        ha='center', fontsize=13, fontweight='bold', color=INK)
box(ax, 4.6, 4.3, 2.8, 1.1, 'WAITING_REVIEW', fs=10)
box(ax, 0.6, 1.6, 2.8, 1.1, 'CANCELLED\nreject', fc='#fdecea', ec=WARN, fs=9)
box(ax, 4.6, 1.6, 2.8, 1.1, 'SUCCEEDED\napprove / v2', fc='#e8f3e9', ec='#2f7d4f', fs=9)
box(ax, 8.6, 1.6, 2.8, 1.1, '409 conflict\nduplicate key', fc='#fff4e5', ec='#b27a1f', fs=9)
box(ax, 4.6, 0.1, 2.8, 0.9, 'audit.jsonl\nhash chain', fs=9)
arrow(ax, 5.2, 4.3, 2.9, 2.7, 'reject')
arrow(ax, 6.0, 4.3, 6.0, 2.7, 'submit_review')
arrow(ax, 7.0, 4.3, 9.2, 2.7, 'replay')
arrow(ax, 8.6, 2.15, 7.4, 2.15, 'retry with new key', color='#b27a1f')
arrow(ax, 6.0, 1.6, 6.0, 1.0, 'append receipt')
fig.savefig(OUT / 'fig-review-state.png', dpi=200, bbox_inches='tight', facecolor='#fffff8')
plt.close(fig)

# Fig 3: quadrant model
fig, ax = plt.subplots(figsize=(8, 6))
ax.set_xlim(-0.4, 4)
ax.set_ylim(-0.4, 4)
ax.axis('off')
ax.add_patch(Rectangle((0, 0), 3.6, 3.6, facecolor='white', edgecolor=INK, linewidth=1.2))
ax.plot([1.8, 1.8], [0, 3.6], color=INK, lw=1)
ax.plot([0, 3.6], [1.8, 1.8], color=INK, lw=1)
cells = [
    (0.9, 2.7, 'P1\nurgent × important\nflag + age >= 24h', '#fdecea', WARN),
    (2.7, 2.7, 'P2\nimportant only\nflag + fresh', '#fff4e5', '#b27a1f'),
    (0.9, 0.9, 'P3\nurgent only\nclean + stale', '#eaf2fa', ACCENT),
    (2.7, 0.9, 'P4\nneither\nclean + fresh', '#f2f4f6', '#64748b'),
]
for x, y, t, fc, ec in cells:
    ax.text(x, y, t, ha='center', va='center', fontsize=9, color=INK)
    ax.add_patch(Rectangle((x - 0.78, y - 0.72), 1.56, 1.44, fill=False, edgecolor=ec, lw=1.2))
ax.text(1.8, 3.85, 'Urgency: stale (left) to fresh (right)', ha='center', fontsize=10, fontweight='bold')
ax.text(-0.1, 1.8, 'Importance: flagged (top) to clean (bottom)',
        ha='center', va='center', rotation=90, fontsize=10, fontweight='bold')
ax.text(1.8, -0.22, 'F12 ordering: P1 > P2/P3/P4, oldest first within a quadrant',
        ha='center', fontsize=9, style='italic')
ax.set_title('Deterministic importance x urgency queue (F12)', fontsize=12, fontweight='bold')
fig.savefig(OUT / 'fig-quadrant.png', dpi=200, bbox_inches='tight', facecolor='#fffff8')
plt.close(fig)

# Fig 4: audit hash chain
fig, ax = setup((12, 4.4))
ax.set_ylim(0, 4.4)
ax.text(6, 4.05, 'Append-only hash-chained audit log (F7)',
        ha='center', fontsize=13, fontweight='bold', color=INK)
xs = [0.5, 4.5, 8.5]
for i, x in enumerate(xs, 1):
    box(ax, x, 1.4, 3.0, 1.6,
        'Record %d\nseq=%d\nprev_hash = H%d\nhash = H%d' % (i, i, i - 1, i),
        fs=9)
for x in [3.5, 7.5]:
    arrow(ax, x, 2.2, x + 1.0, 2.2, 'prev_hash', dy=0.15)
ax.text(6, 0.55, 'H0 = 64 zeros;  Hk = SHA256(prev_hash || newline || canonical JSON without hash)',
        ha='center', fontsize=9, color=INK)
ax.text(6, 0.15, 'An edit or deletion breaks the link; verify_chain() names the first broken record.',
        ha='center', fontsize=8.5, style='italic', color=INK)
fig.savefig(OUT / 'fig-audit-chain.png', dpi=200, bbox_inches='tight', facecolor='#fffff8')
plt.close(fig)

# Crop window chrome from one real UI capture used as evidence in Chapter 5.
SHOTS = Path(r'D:\projects\thesis\workbench\screenshots')
for name, target in [
    ('v3-inbox.png', 'fig-ui-inbox.png'),
    ('v3-detail.png', 'fig-ui-detail.png'),
    ('v3-modal.png', 'fig-ui-review-modal.png'),
    ('v3-library.png', 'fig-ui-library.png'),
    ('i18n-en.png', 'fig-ui-english.png'),
    ('i18n-zh.png', 'fig-ui-chinese.png'),
    ('final-after.png', 'fig-ui-after.png'),
    ('live-audit', 'fig-ui-audit.png'),
]:
    src = Path(r'D:\artifect\gallery\WB-audit-chain-EN.png') if name == 'live-audit' else SHOTS / name
    if name == 'live-audit':
        target = 'fig-ui-audit.png'
    if src.exists():
        im = Image.open(src)
        top = min(44, max(0, im.height - 1))
        im.crop((0, top, im.width, im.height)).save(OUT / target)

# Fig 5: entity model consumed by the workbench, with the relations drawn
fig, ax = setup((12, 7.2))
ax.set_ylim(0, 8)
ax.text(6, 7.65, 'Entity model consumed by the workbench',
        ha='center', fontsize=13, fontweight='bold', color=INK)
entities = [
    (0.4, 5.4, 'Company\nobject_id, object_name'),
    (4.6, 5.4, 'Event\nevent_ref, source_url'),
    (8.8, 5.4, 'ResearchTask\ntask_id, status, period'),
    (0.4, 2.6, 'Evidence\nmetric_id, value, unit'),
    (4.6, 2.6, 'ContextBundle\narm, owner, excerpt'),
    (8.8, 2.6, 'Brief v1 / v2\nFACT / CALC / INFERENCE'),
]
for x, y, text in entities:
    box(ax, x, y, 2.8, 1.5, text, fs=8.5)
box(ax, 8.8, 0.1, 2.8, 1.4, 'ReviewAction / AuditRecord\nverdict, reviewer, hash', fs=8.5)
arrow(ax, 3.2, 6.15, 4.6, 6.15, 'R2b')
arrow(ax, 7.4, 6.15, 8.8, 6.15, 'R1')
arrow(ax, 10.2, 5.4, 10.2, 4.1, 'R4')
arrow(ax, 3.2, 3.35, 4.6, 3.35, 'supplies')
arrow(ax, 7.4, 3.35, 8.8, 3.35, 'R2')
arrow(ax, 10.2, 2.6, 10.2, 1.5, 'R5')
ax.text(6, 0.05, 'R6 links audit records in an append-only hash chain.',
        ha='center', fontsize=8.5, color=INK)
fig.savefig(OUT / 'fig-entities.png', dpi=200, bbox_inches='tight', facecolor='#fffff8')
plt.close(fig)

# Fig 6: relation model drawn as entity pairs
fig, ax = setup((12, 6.4))
ax.set_ylim(0, 6.4)
ax.text(6, 6.05, 'Relations recorded by the workbench',
        ha='center', fontsize=13, fontweight='bold', color=INK)
rel_entities = [
    (0.4, 4.3, 'Event\nEV-*'),
    (3.4, 4.3, 'ResearchTask\nperiod, status'),
    (6.4, 4.3, 'Brief v1\nmodel draft'),
    (9.4, 4.3, 'Brief v2\nrevised text'),
    (0.4, 1.6, 'Company\nsubject / owner'),
    (3.4, 1.6, 'Evidence\nfrozen pack'),
    (6.4, 1.6, 'ReviewAction\nverdict'),
    (9.4, 1.6, 'AuditRecord\nhash chain'),
]
for x, y, text in rel_entities:
    box(ax, x, y, 2.2, 1.2, text, fs=8)
arrow(ax, 2.6, 4.9, 3.4, 4.9, 'R1')
arrow(ax, 5.6, 4.9, 6.4, 4.9, 'writes')
arrow(ax, 8.6, 4.9, 9.4, 4.9, 'R4')
arrow(ax, 9.6, 4.3, 7.5, 2.8, 'R5')
arrow(ax, 8.6, 2.2, 9.4, 2.2, 'R6')
arrow(ax, 4.5, 2.8, 4.5, 4.3, 'R2')
arrow(ax, 1.5, 4.3, 1.5, 2.8, 'R2b')
fig.savefig(OUT / 'fig-relations.png', dpi=200, bbox_inches='tight', facecolor='#fffff8')
plt.close(fig)

# Fig 7: workspace architecture
fig, ax = setup((12, 6.2))
ax.set_ylim(0, 6.2)
ax.text(6, 5.9, 'Workspace architecture and contract channels',
        ha='center', fontsize=13, fontweight='bold', color=INK)
box(ax, 0.3, 3.5, 2.6, 1.4, 'wb-app\nGPUI desktop UI\nEN / Chinese', fs=9)
box(ax, 3.6, 3.5, 2.6, 1.4, 'wb-core\nmodels, guardrail\nbinding, audit, MCP', fs=9)
box(ax, 6.9, 3.5, 2.6, 1.4, 'wb-mock\nresearch service\nreal-run fixtures', fs=9)
box(ax, 10.2, 3.5, 1.5, 1.4, 'upstream\nservice', fs=9)
box(ax, 3.6, 1.0, 2.6, 1.1, 'I2 Markdown vault', fs=9)
box(ax, 6.9, 1.0, 2.6, 1.1, 'I1 webhook / I3 MCP', fs=9)
arrow(ax, 2.9, 4.2, 3.6, 4.2, 'uses')
arrow(ax, 6.2, 4.2, 6.9, 4.2, 'HTTP')
arrow(ax, 9.5, 4.2, 10.2, 4.2, 'contract')
arrow(ax, 4.9, 3.5, 4.9, 2.1, 'read / write')
arrow(ax, 8.2, 3.5, 8.2, 2.1, 'notify / submit')
fig.savefig(OUT / 'fig-architecture.png', dpi=200, bbox_inches='tight', facecolor='#fffff8')
plt.close(fig)

print('figures written to', OUT)
for p in sorted(OUT.glob('*.png')):
    print(p.name, p.stat().st_size)
