#!/usr/bin/env python3
"""Check the website tarball the way the deploy host will: every member is a plain file or a
directory, and none carries a setuid, setgid or sticky bit.

Usage: check-site-archive.py ci-out/tokito-ui-site-site-vX.Y.Z.tar.gz
"""
import stat
import sys
import tarfile

KINDS = {
    tarfile.REGTYPE: "-",
    tarfile.AREGTYPE: "-",
    tarfile.DIRTYPE: "d",
}


def problems(path):
    out = []
    with tarfile.open(path, "r:*") as archive:
        members = archive.getmembers()
    if not members:
        out.append(f"{path}: the archive is empty")
    for member in members:
        if member.type not in KINDS:
            kind = "a symlink" if member.issym() else "a hard link" if member.islnk() else f"type {member.type!r}"
            out.append(f"{member.name}: is {kind}, not a plain file or directory")
        if member.mode & (stat.S_ISUID | stat.S_ISGID | stat.S_ISVTX):
            out.append(f"{member.name}: has a setuid, setgid or sticky bit ({member.mode:o})")
        if member.uid != 0 or member.gid != 0:
            out.append(f"{member.name}: is owned by {member.uid}:{member.gid}, not 0:0")
    return out


def main(argv):
    if len(argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    found = problems(argv[1])
    for problem in found:
        print(problem)
    if found:
        print(f"check-site-archive: {len(found)} problem(s)", file=sys.stderr)
        return 1
    print("check-site-archive: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
