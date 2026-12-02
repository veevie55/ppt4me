#!/usr/bin/env python3
"""Regenerate ppt4Me artwork from the committed scalable SVG (no app build needed).

Dependencies: rsvg-convert, Pillow>=12, svgpathtools, ds_store, mac_alias.
Install assets/fonts/Sarabun*.ttf in fontconfig before rendering the Thai diagram.
Run from any directory: python3 packaging/regenerate-artwork.py
"""
import base64
import hashlib
import importlib.util
import io
import json
import struct
import subprocess
import tempfile
import xml.etree.ElementTree as ET
import zipfile
from pathlib import Path

from PIL import Image
from svgpathtools import parse_path, Line, QuadraticBezier, CubicBezier

ROOT = Path(__file__).resolve().parents[1]
ICON = ROOT / "assets/app-icon"
SVG = ICON / "hicolor/scalable/apps/ai.storyteller.deckcraft.svg"
READ = ROOT / "assets/readme"
DMG = ROOT / "packaging/macos/dmg"
NS = "http://www.w3.org/2000/svg"
SIZES = (16, 24, 32, 48, 64, 128, 256, 512)
ICO_SIZES = (16, 20, 24, 32, 40, 48, 64, 128, 256)
ICNS_SLOTS = {"icp4":16, "icp5":32, "ic11":32, "icp6":64, "ic12":64,
              "ic07":128, "ic08":256, "ic13":256, "ic09":512, "ic14":512, "ic10":1024}


def render(path, width):
    path = Path(path)
    if path.resolve() == (DMG / "background.svg").resolve():
        # librsvg restricts references that escape the source directory. Embed the exact
        # regenerated PNG for this render without modifying the linked SVG source.
        link = "../../../assets/app-icon/deckcraft-1024.png"
        raw = path.read_text()
        assert raw.count(link) == 2
        uri = "data:image/png;base64," + base64.b64encode((ICON / "deckcraft-1024.png").read_bytes()).decode("ascii")
        data = subprocess.check_output(["rsvg-convert", "-w", str(width)], input=raw.replace(link, uri).encode("utf-8"))
    else:
        data = subprocess.check_output(["rsvg-convert", "-w", str(width), str(path)])
    with Image.open(io.BytesIO(data)) as im:
        return im.convert("RGBA")


def png(im):
    buf = io.BytesIO()
    im.save(buf, "PNG", optimize=True)
    return buf.getvalue()


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def ico_frame(im):
    """Classic 32-bit BGRA DIB + bottom-up AND mask; large frame uses PNG."""
    w, h = im.size
    if w == 256:
        return png(im)
    flip = im.transpose(Image.Transpose.FLIP_TOP_BOTTOM)
    data = flip.tobytes("raw", "BGRA")
    stride = ((w + 31) // 32) * 4
    mask = bytearray(stride * h)
    for y in range(h):
        for x in range(w):
            if flip.getpixel((x, y))[3] == 0:
                mask[y * stride + x // 8] |= 0x80 >> (x % 8)
    return struct.pack("<IiiHHIIiiII", 40, w, h * 2, 1, 32, 0,
                       len(data) + len(mask), 0, 0, 0, 0) + data + mask


def write_ico(path, frames):
    offset = 6 + 16 * len(ICO_SIZES)
    entries, payload = [], []
    for n in ICO_SIZES:
        data = ico_frame(frames[n])
        entries.append(struct.pack("<BBBBHHII", n % 256, n % 256, 0, 0, 1, 32, len(data), offset))
        payload.append(data)
        offset += len(data)
    path.write_bytes(struct.pack("<HHH", 0, 1, len(entries)) + b"".join(entries + payload))
    with Image.open(path) as im:
        assert im.ico.sizes() == {(s,s) for s in ICO_SIZES}
        for n in ICO_SIZES:
            assert im.ico.getimage((n,n)).size == (n,n)


def write_icns(path, frames):
    chunks = []
    for tag, n in ICNS_SLOTS.items():
        data = png(frames[n])
        chunks.append(tag.encode("ascii") + struct.pack(">I", len(data) + 8) + data)
    payload = b"".join(chunks)
    path.write_bytes(b"icns" + struct.pack(">I", len(payload) + 8) + payload)
    with Image.open(path) as im:
        im.load()
        assert im.size == (1024, 1024)


def rgb(value):
    return {"r":int(value[1:3],16), "g":int(value[3:5],16),
            "b":int(value[5:7],16), "a":255}


def fill(value):
    if not value or value == "none":
        return {"kind":"none"}
    return {"kind":"solid", "color":{"base":{"kind":"rgb", "rgb":rgb(value)}}}


def rect_path(x, y, w, h, r):
    r = min(r, w/2, h/2)
    if not r:
        return f"M{x} {y} L{x+w} {y} L{x+w} {y+h} L{x} {y+h} Z"
    k = r * 0.5522847498307936
    return (f"M{x+r} {y} L{x+w-r} {y} "
            f"C{x+w-r+k} {y} {x+w} {y+r-k} {x+w} {y+r} L{x+w} {y+h-r} "
            f"C{x+w} {y+h-r+k} {x+w-r+k} {y+h} {x+w-r} {y+h} L{x+r} {y+h} "
            f"C{x+r-k} {y+h} {x} {y+h-r+k} {x} {y+h-r} L{x} {y+r} "
            f"C{x} {y+r-k} {x+r-k} {y} {x+r} {y} Z")


def circle_path(x, y, r):
    k = r * 0.5522847498307936
    return (f"M{x+r} {y} C{x+r} {y+k} {x+k} {y+r} {x} {y+r} "
            f"C{x-k} {y+r} {x-r} {y+k} {x-r} {y} "
            f"C{x-r} {y-k} {x-k} {y-r} {x} {y-r} "
            f"C{x+k} {y-r} {x+r} {y-k} {x+r} {y} Z")


def editable_source():
    """Keep the original native package/master and replace slide art by editable vector shapes."""
    path = ICON / "icon-source.deckcraft"
    with zipfile.ZipFile(path) as z:
        entries = [(i, z.read(i.filename)) for i in z.infolist()]
    manifest = json.loads(dict((i.filename, b) for i,b in entries)["presentation.json"])
    p = manifest["presentation"]
    assert len(p["slides"]) == 1, "Unexpected icon-source slide count"
    slide = p["slides"][0]
    assert abs(p["slideSize"]["width"] - p["slideSize"]["height"]) < 1e-6
    scale = p["slideSize"]["width"] / 512
    generated = slide["shapes"] and all(s.get("name","").startswith("Icon ") for s in slide["shapes"])
    old_id = min(s["id"] for s in slide["shapes"])-2 if generated else p["nextId"]
    shapes = []
    for i, node in enumerate(ET.parse(SVG).getroot()):
        tag = node.tag.removeprefix("{" + NS + "}")
        if tag == "title":
            continue
        assert tag in ("rect", "circle", "path"), tag
        a = node.attrib
        get = lambda k: float(a.get(k, 0))
        if tag == "rect":
            d = rect_path(get("x"),get("y"),get("width"),get("height"),get("rx"))
        elif tag == "circle":
            d = circle_path(get("cx"),get("cy"),get("r"))
        else:
            d = a["d"]
        geometry = parse_path(d)
        x0,x1,y0,y1 = geometry.bbox()
        w,h = max(x1-x0, 1),max(y1-y0, 1)
        subpaths = []
        for sub in geometry.continuous_subpaths():
            def pt(z):
                return f"{z.real-x0:.6f} {z.imag-y0:.6f}"
            parts = ["M " + pt(sub[0].start)]
            for seg in sub:
                if isinstance(seg, Line):
                    parts.append("L " + pt(seg.end))
                elif isinstance(seg, QuadraticBezier):
                    parts.append("Q " + pt(seg.control) + " " + pt(seg.end))
                elif isinstance(seg, CubicBezier):
                    parts.append("C " + pt(seg.control1) + " " + pt(seg.control2) + " " + pt(seg.end))
                else:
                    raise ValueError(type(seg))
            if sub.isclosed():
                parts.append("Z")
            subpaths.append({"w":w,"h":h,"d":" ".join(parts),"stroke":True})
        line = {"fill":fill(a.get("stroke","none")), "width":float(a.get("stroke-width",1))*scale,
                "cap":a.get("stroke-linecap","flat").replace("butt","flat"),"join":"round"}
        shapes.append({"id":old_id+i+1,"name":f"Icon {i:02d} {tag}",
                       "kind":{"type":"shape"},"xfrm":{"x":x0*scale,"y":y0*scale,
                       "w":w*scale,"h":h*scale,"rot":0,"flipH":False,"flipV":False},
                       "geom":{"kind":"custom","paths":subpaths},
                       "fill":fill(a.get("fill","#000000")),"line":line})
    slide["shapes"] = shapes
    slide["showMasterShapes"] = False
    slide["animations"] = []
    slide["comments"] = []
    p["nextId"] = max(p["nextId"], old_id + len(shapes) + 2)
    # Use stable shape IDs on subsequent runs rather than growing the ID counter.
    # Preserve all package members and their original metadata.
    raw = json.dumps(manifest, ensure_ascii=False, separators=(",",":")).encode("utf-8")
    with zipfile.ZipFile(path, "w") as z:
        for info, data in entries:
            z.writestr(info, raw if info.filename == "presentation.json" else data)
    with zipfile.ZipFile(path) as z:
        assert z.testzip() is None
        assert len(json.loads(z.read("presentation.json"))["presentation"]["slides"][0]["shapes"]) == len(shapes)


def main():
    stable = {n:render(SVG,n) for n in sorted(set(SIZES + ICO_SIZES + (1024,)))}
    nightly_path = None
    with tempfile.TemporaryDirectory() as td:
        nightly_path = Path(td) / "nightly.svg"
        s = SVG.read_text()
        marker = 'rx="111.84" fill="#F26B1D"'
        assert s.count(marker) == 1
        nightly_path.write_text(s.replace(marker, 'rx="111.84" fill="#A6420C"'))
        nightly = {n:render(nightly_path,n) for n in stable}
    for n in SIZES:
        path = ICON / f"hicolor/{n}x{n}/apps/ai.storyteller.deckcraft.png"
        path.write_bytes(png(stable[n]))
    (ICON/"deckcraft-1024.png").write_bytes(png(stable[1024]))
    (ICON/"deckcraft-nightly.png").write_bytes(png(nightly[256]))
    (ICON/"deckcraft-nightly-1024.png").write_bytes(png(nightly[1024]))
    for suffix, frames in (("",stable),("-nightly",nightly)):
        write_ico(ICON/f"deckcraft{suffix}.ico",frames)
        write_icns(ICON/f"deckcraft{suffix}.icns",frames)
    editable_source()
    # Generate the retained PNG fallback from the same diagram, at its native dimensions.
    (READ/"workflow-th.png").write_bytes(png(render(READ/"workflow-th.svg",1200)))
    # Reuse the existing 1x/2x, fixed-profile and padding-byte TIFF writer; do not touch DS_Store.
    spec = importlib.util.spec_from_file_location("dmg_generate", DMG/"generate.py")
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    mod.render = lambda svg,width,out: render(svg,width).convert("RGB")
    # The preview icon must be visible (not silently dropped as an external resource).
    preview = render(DMG/"background.svg",660)
    colors = preview.crop((50,120,182,255)).convert("RGB").getcolors(660*400)
    assert colors and any(n > 20 and max(c) - min(c) < 12 and c[0] > 210 for n,c in colors), "DMG preview icon not rendered"
    mod.write_tiff(str(DMG/"background.svg"),str(DMG/"background.tiff"))
    with Image.open(DMG/"background.tiff") as im:
        assert im.n_frames == 2 and im.size == (660,400) and im.info["dpi"] == (72,72)
        im.seek(1)
        assert im.size == (1320,800) and im.info["dpi"] == (144,144)
    provenance = json.loads((ICON/"nightly-provenance.json").read_text())
    provenance["inputs"] = [{"path":str(SVG.relative_to(ROOT)), "sha256":sha(SVG),
                             "purpose":"common editable-vector artwork for stable and Nightly"}]
    provenance["method"] = {
        "kind":"original code-generated derivative of the project-owned icon",
        "original_palette":{"ink":"#242424","paper":"#F5F5F5","background":"#F26B1D"},
        "nightly_background":"#A6420C",
        "transform":"Change only the outer tile fill in the canonical SVG. Render each size independently; retain the gold frame, slide content and alpha.",
        "generator":"packaging/regenerate-artwork.py",
        "generator_sha256":sha(Path(__file__))
    }
    provenance["outputs"] = {str(p.relative_to(ROOT)):sha(p) for p in
        [ICON/"deckcraft-nightly.png",ICON/"deckcraft-nightly.ico",ICON/"deckcraft-nightly-1024.png",ICON/"deckcraft-nightly.icns"]}
    provenance["ico_frame_sizes"] = list(ICO_SIZES)
    provenance["icns_png_slots"] = ICNS_SLOTS
    provenance["validation"] = "PNG dimensions, ICO frames, ICNS decoding, native ZIP CRC and two-resolution TIFF checked by the generator; native OS qualification remains unrun."
    (ICON/"nightly-provenance.json").write_text(json.dumps(provenance,indent=2)+"\n")
    print("Regenerated stable and Nightly icons, editable source, workflow PNG and DMG TIFF.")


if __name__ == "__main__":
    main()
