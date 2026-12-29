"""Read numbered N4950 clauses from the PDF independently of the HTML source."""

import re
from itertools import pairwise
from pathlib import Path

import pymupdf


def _ranges(toc: list) -> dict[str, tuple[int, int]]:
    """Top-level bookmarks delimit clauses and indices, in zero-based PDF offsets."""
    roots = [(title, page - 1) for depth, title, page in toc if depth == 1]
    return {title: (start, end) for (title, start), (_, end) in pairwise(roots)}


def chapter_pages(pdf_path: Path) -> dict[int, tuple[int, int]]:
    """Return inclusive printed page ranges for the numbered main clauses."""
    with pymupdf.open(pdf_path) as doc:
        return {
            int(title.split()[0]): (int(doc[start].get_label()), int(doc[end - 1].get_label()))
            for title, (start, end) in _ranges(doc.get_toc()).items()
            if title.split()[0].isdigit()
        }


def pdf_headings(pdf_path: Path, chapters: tuple[int, ...]) -> list[dict]:
    """Combine the outline with the PDF's own alphabetical index of clause labels."""
    with pymupdf.open(pdf_path) as doc:
        toc = doc.get_toc()
        ranges = _ranges(toc)
        roots = {int(t.split()[0]): r for t, r in ranges.items() if t.split()[0].isdigit()}
        if not chapters or len(set(chapters)) != len(chapters) or set(chapters) - roots.keys():
            raise ValueError(f"Expected distinct main clauses from N4950, got {chapters}")

        start, end = ranges["Cross-references"]
        index = "\n".join(doc[i].get_text() for i in range(start, end))
        labels = {
            sid: label
            for label, sid in re.findall(r"([\w.]+)\s+\((?:Clause )?(\d+(?:\.\d+)*)\)", index)
            if int(sid.split(".")[0]) in chapters
        }
        headings = {}
        for depth, heading, page in toc:
            sid, _, title = heading.partition(" ")
            if not sid.split(".")[0].isdigit() or int(sid.split(".")[0]) not in chapters:
                continue
            if sid not in labels or depth != sid.count(".") + 1 or sid in headings:
                raise ValueError(f"Inconsistent PDF bookmark: {heading}")
            headings[sid] = dict(section_id=sid, label=labels[sid], title=title,
                                 page=int(doc[page - 1].get_label()))

        # Glossary terms are indexed but do not have individual bookmarks.
        missing = labels.keys() - headings.keys()
        for chapter in {int(sid.split(".")[0]) for sid in missing}:
            for i in range(*roots[chapter]):
                text = doc[i].get_text()
                for sid, label, title in re.findall(r"^(\d+\.\d+)\s+\[([\w.]+)\]\s+(.+)$", text, re.M):
                    if sid in missing and labels[sid] == label:
                        headings[sid] = dict(section_id=sid, label=label, title=title,
                                             page=int(doc[i].get_label()))
        if labels.keys() != headings.keys():
            raise ValueError(f"Missing PDF headings: {labels.keys() - headings.keys()}")
        return sorted(headings.values(), key=lambda h: tuple(map(int, h["section_id"].split("."))))
