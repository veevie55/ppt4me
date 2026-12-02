#!/usr/bin/env python3
"""Download and verify the pinned open font database into assets/fonts/system-db."""

from __future__ import annotations

import hashlib
import os
import shutil
import sys
import tarfile
import tempfile
import urllib.request
from pathlib import Path, PurePosixPath


ROOT = Path(__file__).resolve().parent.parent
TARGET = ROOT / "assets" / "fonts" / "system-db"
FONT_REPO = "storytold/craft-fonts"
FONT_COMMIT = "c1db6d1a8ed772191241c3d185e2104be84d8691"
ARCHIVE_URL = f"https://codeload.github.com/{FONT_REPO}/tar.gz/{FONT_COMMIT}"
REVISION_FILE = ".ppt4me-font-db-revision"
MAX_ARCHIVE_BYTES = 128 * 1024 * 1024
MANIFESTS = ("fonts/manifest.txt", "fonts/latin-manifest.txt", "fonts/simplified-chinese-manifest.txt")


def verify_database(root: Path) -> tuple[int, int]:
    """Check all manifest paths, hashes and OFL notices before Cargo embeds the database."""
    files: set[str] = set()
    rows = 0
    for manifest_name in MANIFESTS:
        manifest = root / manifest_name
        if not manifest.is_file():
            raise RuntimeError(f"missing font manifest: {manifest_name}")
        for line in manifest.read_text(encoding="utf-8").splitlines():
            line = line.strip()
            if not line or line.startswith("#"):
                continue
            fields = [field.strip() for field in line.split(" | ")]
            if len(fields) < 8:
                raise RuntimeError(f"malformed font manifest row in {manifest_name}: {line}")
            family, style, file_name, _scripts, licence, licence_file, expected_sha, _source = fields[:8]
            relative = PurePosixPath(file_name)
            if relative.is_absolute() or ".." in relative.parts:
                raise RuntimeError(f"unsafe font asset path in {manifest_name}: {file_name}")
            asset = root.joinpath(*relative.parts)
            if not asset.is_file():
                raise RuntimeError(f"missing font file for {family} {style}: {file_name}")
            if file_name not in files:
                actual_sha = hashlib.sha256(asset.read_bytes()).hexdigest()
                if actual_sha != expected_sha.lower():
                    raise RuntimeError(f"SHA-256 mismatch for {family} {style}: {file_name}")
                files.add(file_name)
            if licence.startswith("OFL"):
                licence_path = PurePosixPath(licence_file)
                if licence_path.is_absolute() or ".." in licence_path.parts:
                    raise RuntimeError(f"unsafe licence path in {manifest_name}: {licence_file}")
                notice = root.joinpath(*licence_path.parts)
                if not notice.is_file() or b"SIL OPEN FONT LICENSE" not in notice.read_bytes()[:4096]:
                    raise RuntimeError(f"missing or invalid OFL notice for {family} {style}: {licence_file}")
            rows += 1
    return rows, len(files)


def download_archive(path: Path) -> None:
    request = urllib.request.Request(ARCHIVE_URL, headers={"User-Agent": "ppt4me-font-database"})
    with urllib.request.urlopen(request, timeout=120) as response, path.open("wb") as out:
        total = 0
        while chunk := response.read(1024 * 1024):
            total += len(chunk)
            if total > MAX_ARCHIVE_BYTES:
                raise RuntimeError(f"font archive exceeds {MAX_ARCHIVE_BYTES // (1024 * 1024)} MiB")
            out.write(chunk)


def extract_archive(archive: Path, destination: Path) -> None:
    """Extract regular files only, rejecting traversal and links in the upstream archive."""
    with tarfile.open(archive, mode="r:gz") as bundle:
        members = bundle.getmembers()
        roots = {PurePosixPath(member.name).parts[0] for member in members if PurePosixPath(member.name).parts}
        if len(roots) != 1:
            raise RuntimeError("unexpected font archive layout")
        archive_root = next(iter(roots))
        for member in members:
            parts = PurePosixPath(member.name).parts
            if not parts or parts[0] != archive_root or ".." in parts:
                raise RuntimeError(f"unsafe font archive entry: {member.name}")
            relative = parts[1:]
            if not relative:
                continue
            output = destination.joinpath(*relative)
            if member.isdir():
                output.mkdir(parents=True, exist_ok=True)
                continue
            if not member.isfile():
                raise RuntimeError(f"unsupported font archive entry: {member.name}")
            output.parent.mkdir(parents=True, exist_ok=True)
            source = bundle.extractfile(member)
            if source is None:
                raise RuntimeError(f"could not read font archive entry: {member.name}")
            with source, output.open("wb") as out:
                shutil.copyfileobj(source, out)
            os.chmod(output, member.mode & 0o755)


def cached_database_is_valid() -> bool:
    marker = TARGET / REVISION_FILE
    if not marker.is_file() or marker.read_text(encoding="ascii").strip() != FONT_COMMIT:
        return False
    try:
        verify_database(TARGET)
    except (OSError, RuntimeError, UnicodeError):
        return False
    return True


def main() -> int:
    if cached_database_is_valid():
        rows, files = verify_database(TARGET)
        print(f"Verified cached font database: {rows} manifest rows, {files} font files ({FONT_COMMIT[:12]})")
        return 0

    TARGET.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="ppt4me-font-db-", dir=TARGET.parent) as temporary:
        work = Path(temporary)
        archive = work / "font-database.tar.gz"
        extracted = work / "database"
        extracted.mkdir()
        print(f"Downloading {FONT_REPO}@{FONT_COMMIT} into {TARGET.relative_to(ROOT)}", flush=True)
        download_archive(archive)
        extract_archive(archive, extracted)
        rows, files = verify_database(extracted)
        (extracted / REVISION_FILE).write_text(FONT_COMMIT + "\n", encoding="ascii")

        old = TARGET.with_name(TARGET.name + ".old")
        if old.exists():
            shutil.rmtree(old)
        if TARGET.exists():
            TARGET.rename(old)
        extracted.rename(TARGET)
        if old.exists():
            shutil.rmtree(old)

    print(f"Font database ready: {rows} manifest rows, {files} font files ({FONT_COMMIT[:12]})")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as exc:  # concise diagnostics in local builds and CI
        print(f"prepare_font_database: {exc}", file=sys.stderr)
        raise SystemExit(1)
