"""Build a tree of selected N4950 chapters and check it against the complete PDF."""

import argparse
import hashlib
import json
import re
import tomllib
from pathlib import Path
from urllib.request import urlopen

from lxml import html

from verify_pdf import pdf_headings

DATA = Path(__file__).parent / "data"
HTML = "https://timsong-cpp.github.io/cppwp/n4950/"
PDF = "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2023/n4950.pdf"
PINNED = {
    name: digest
    for digest, name in (line.split() for line in (DATA / "sources.sha256").read_text(encoding="utf-8").splitlines())
}


def source(name: str, url: str) -> Path:
    path = DATA / "raw" / name
    path.parent.mkdir(parents=True, exist_ok=True)
    if path.exists():
        content = path.read_bytes()
    else:
        with urlopen(url, timeout=60) as response:
            content = response.read()
    if name in PINNED and hashlib.sha256(content).hexdigest() != PINNED[name]:
        raise ValueError(f"{name} does not match the pinned N4950 source at {url}")
    if not path.exists():
        path.write_bytes(content)
    return path


def chapter_index() -> dict[int, str]:
    path = source("index.html", HTML)
    doc = html.parse(str(path), html.HTMLParser(encoding="utf-8"))
    return {
        int(a.text): a.getparent().getparent().get("id")
        for a in doc.xpath('//div[@class="wrapper"]/div[@id]/h2/a[@class="secnum"]')
        if a.text and a.text.isdecimal()
    }


def block_text(node) -> str:
    """Keep punctuation, code whitespace, list labels and table cells."""
    for tag in node.xpath('.//*[@class="sourceLinkParent" or @class="itemDeclLink" '
                          'or @class="footnoteBacklink" or @class="footnotenum"]'
                          '|./div[@class="marginalizedparent"]|.//svg//title'):
        tag.drop_tree()
    for tag in node.xpath('.//a[@class="footnoteref"]'):
        tag.text = f" [{tag.text}]"
    for tag in node.xpath('.//a[@class="marginalized"]'):
        tag.tail = " " + (tag.tail or "")

    def render(tag):
        if tag.get("class") == "codeblock":
            return "\n" + tag.text_content().rstrip() + "\n"
        if tag.tag == "tr":
            cells = tag.xpath('./td[not(@class="hidden")]')
            return "\n" + " | ".join(" ".join(c.text_content().split()) for c in cells) + "\n"
        if tag.tag == "br":
            return "\n"
        if not isinstance(tag.tag, str):
            return ""
        s = re.sub(r"\s+", " ", tag.text or "")
        for child in tag:
            s += render(child) + re.sub(r"\s+", " ", child.tail or "")
        if tag.tag in ("li", "text") or tag.get("class") in (
            "texpara", "example", "note", "figure", "bnf", "simplebnf", "itemize"
        ):
            return "\n" + s.strip() + "\n"
        return s

    return re.sub(r"\n(?: *\n)+", "\n", render(node)).strip()


def blocks(node):
    number = 0
    for child in node.xpath('./div[not(@class="section")]'):
        kind = child.get("class").split()[0]
        if kind == "footnoteSeparator":
            continue
        if kind == "para":
            number += 1
            actual = child.xpath('string(./div[@class="marginalizedparent"]/a)')
            if actual != str(number):
                raise ValueError(f"Unexpected paragraph number at {child.get('id')}")
            num = number
        elif kind == "footnote":
            num = int(child.get("id").split("-")[-1])
        elif kind == "texpara":
            if not child.text_content().strip():
                continue
            kind = "grammar" if child.xpath('.//div[@class="bnf" or @class="simplebnf"]') else "text"
            num = None
        else:
            raise ValueError(f"Unexpected content: {kind}")
        # A link title starts with the true target number, even for named links.
        refs = set()
        for title in child.xpath('.//a[@href and @title]/@title'):
            match = re.match(r"^((?:\d+|[A-Z])(?:\.\d+)*)\u2003", title)
            if match:
                refs.add(match[1])
        yield dict(kind=kind, number=num, anchor=child.get("id"),
                   text=block_text(child), references=sorted(refs))


def parse_chapter(path: Path):
    doc = html.parse(str(path), html.HTMLParser(encoding="utf-8"))
    for node in doc.xpath('//div[@class="wrapper" or @class="section"]'):
        heading = node[0]
        sid = heading.find('a[@class="secnum"]').text
        label = heading.find('a[@class="abbr_ref"]').text_content().strip("[]")
        title = "".join(heading.xpath(
            './/text()[not(ancestor::a[@class="secnum" or @class="abbr_ref"])]'
        ))
        title = " ".join(title.split())
        parent = node.getparent().find('./*/a[@class="secnum"]')
        parent_id = parent.text if parent is not None else None
        if parent_id != (sid.rpartition(".")[0] or None):
            raise ValueError(f"Wrong HTML nesting at {sid}")
        yield dict(section_id=sid, label=label, title=title, parent_id=parent_id,
                   children=[], url=HTML + label, blocks=list(blocks(node)))


def build(chapters: tuple[int, ...]):
    index = chapter_index()
    if not chapters or len(set(chapters)) != len(chapters) or set(chapters) - index.keys():
        raise ValueError(f"Select distinct chapters from {list(index)}")
    chapters = tuple(sorted(chapters))
    pdf = pdf_headings(source("n4950.pdf", PDF), chapters)
    sections = []
    for chapter in chapters:
        slug = index[chapter]
        sections.extend(parse_chapter(source(f"{slug}.html", HTML + slug)))
    by_id = {s["section_id"]: s for s in sections}
    for s, heading in zip(sections, pdf, strict=True):
        if any(s[key] != heading[key] for key in ("section_id", "title", "label")):
            raise ValueError(f"HTML and PDF disagree at {heading['section_id']}")
        s["page"] = heading["page"]
        if s["parent_id"]:
            by_id[s["parent_id"]]["children"].append(s["section_id"])
        targets = {ref for block in s["blocks"] for ref in block["references"]}
        targets.discard(s["section_id"])
        s["internal_refs"] = sorted(targets & by_id.keys())
        s["external_refs"] = sorted(targets - by_id.keys())
    return sections


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--chapters", type=int, nargs="+", help="Separate exploratory run")
    args = parser.parse_args()
    config = tomllib.loads((DATA.parent / "experiment.toml").read_text(encoding="utf-8"))
    chapters = tuple(args.chapters or config["chapters"])
    sections = build(chapters)
    folder = DATA
    if args.chapters:
        folder = DATA / "runs" / "-".join(map(str, sorted(chapters)))
        folder.mkdir(parents=True, exist_ok=True)
    output = folder / "sections.json"
    output.write_text(json.dumps(sections, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    outline = ["# C++23 · N4950", "", "Номера страниц соответствуют печатной нумерации PDF.", ""]
    for s in sections:
        indent = "    " * s["section_id"].count(".")
        outline.append(f"{indent}- [{s['section_id']} {s['title']}]({s['url']}) · стр. {s['page']}")
    (folder / "outline.md").write_text("\n".join(outline) + "\n", encoding="utf-8")
    print(f"Verified {len(sections)} section headings against N4950. Saved {output}")


if __name__ == "__main__":
    main()
