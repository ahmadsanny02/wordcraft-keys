#!/usr/bin/env python3
"""End-to-end headless verification of wordcraft-keys JSON presets against wordcraft-cli."""

import json
import pathlib
import subprocess
import sys
import tempfile

CM_TO_PT = 72.0 / 2.54


def pt(cm: float) -> float:
    return round(cm * CM_TO_PT, 2)


def verify_preset(preset_path: pathlib.Path) -> None:
    tpl = json.loads(preset_path.read_text(encoding="utf-8"))
    ps = tpl["page_setup"]
    bib = tpl["bibliography"]
    cap = tpl["captions"]

    commands = [
        {"command": "layout.size", "params": {"name": ps["paper"]}},
        {
            "command": "layout.margins",
            "params": {
                "top": pt(ps["margin_top_cm"]),
                "bottom": pt(ps["margin_bottom_cm"]),
                "left": pt(ps["margin_left_cm"]),
                "right": pt(ps["margin_right_cm"]),
            },
        },
        {"command": "format.font", "params": {"name": ps["default_font"]}},
        {"command": "format.size", "params": {"size": ps["default_size_pt"]}},
        {
            "command": "layout.pageNumberFormat",
            "params": {"format": ps["front_matter_page_number"], "start": 1},
        },
        {
            "command": "insert.pageNumber",
            "params": {"position": "bottom", "align": "center"},
        },
        {"command": "para.heading1", "params": {}},
        {"command": "para.alignCenter", "params": {}},
        {"command": "text.insert", "params": {"text": "KATA PENGANTAR"}},
        {"command": "text.newParagraph", "params": {}},
        {"command": "text.pageBreak", "params": {}},
        {
            "command": "references.toc",
            "params": {
                "title": "DAFTAR ISI",
                "levels": 4,
                "pageNumbers": True,
                "rightAlign": True,
                "tabLeader": "dot",
                "headingStyles": True,
            },
        },
        {"command": "layout.break", "params": {"kind": "nextPage"}},
        {
            "command": "layout.pageNumberFormat",
            "params": {"format": ps["body_page_number"], "start": 1},
        },
        {"command": "para.heading1", "params": {}},
        {"command": "text.insert", "params": {"text": "BAB I PENDAHULUAN"}},
        {"command": "text.newParagraph", "params": {}},
        {"command": "para.heading2", "params": {}},
        {"command": "text.insert", "params": {"text": "1.1 Latar Belakang"}},
        {"command": "text.newParagraph", "params": {}},
        {"command": "para.normal", "params": {}},
        {"command": "para.justify", "params": {}},
        {
            "command": "para.indents",
            "params": {"left": 0.0, "right": 0.0, "firstLine": pt(1.25)},
        },
        {"command": "para.oneAndHalf", "params": {}},
        {"command": "text.insert", "params": {"text": "Contoh paragraf utama."}},
        {"command": "text.newParagraph", "params": {}},
        {"command": "para.normal", "params": {}},
        {"command": "para.alignCenter", "params": {}},
        {"command": "para.single", "params": {}},
        {"command": "format.size", "params": {"size": cap["size_pt"]}},
        {"command": "format.italic", "params": {"value": cap["italic"]}},
        {
            "command": "text.insert",
            "params": {"text": f"{cap['figure_label']} 1.1 Contoh Gambar"},
        },
        {"command": "text.newParagraph", "params": {}},
        {"command": "text.pageBreak", "params": {}},
        {"command": "para.heading1", "params": {}},
        {"command": "para.alignCenter", "params": {}},
        {"command": "text.insert", "params": {"text": bib["heading_title"]}},
        {"command": "text.newParagraph", "params": {}},
        {"command": "para.normal", "params": {}},
        {"command": "para.justify", "params": {}},
        {
            "command": "para.indents",
            "params": {
                "left": pt(bib["hanging_indent_cm"]),
                "right": 0.0,
                "firstLine": -pt(bib["hanging_indent_cm"]),
            },
        },
        {"command": "para.single", "params": {}},
        {
            "command": "text.insert",
            "params": {"text": "Author. (2026). Reference Entry. Publisher."},
        },
        {"command": "text.newParagraph", "params": {}},
        {"command": "text.pageBreak", "params": {}},
        {"command": "para.heading1", "params": {}},
        {"command": "para.alignCenter", "params": {}},
        {"command": "text.insert", "params": {"text": f"{tpl['appendix']['prefix']} 1"}},
    ]

    with tempfile.TemporaryDirectory() as tmp:
        tmp_dir = pathlib.Path(tmp)
        script_file = tmp_dir / f"{tpl['id']}_script.json"
        out_docx = tmp_dir / f"{tpl['id']}.docx"
        script_file.write_text(
            json.dumps({"template": "blank", "commands": commands, "save": [str(out_docx)]}),
            encoding="utf-8",
        )
        subprocess.run(
            ["wordcraft-cli", "run", "--script", str(script_file)],
            check=True,
        )
        subprocess.run(["wordcraft-cli", "validate", str(out_docx)], check=True)
        print(f"[OK] {tpl['id']} validated successfully")


def main() -> int:
    root = pathlib.Path(__file__).resolve().parent.parent
    presets_dir = root / "src-tauri" / "src" / "templates" / "presets"
    for preset in sorted(presets_dir.glob("*.json")):
        verify_preset(preset)
    return 0


if __name__ == "__main__":
    sys.exit(main())
