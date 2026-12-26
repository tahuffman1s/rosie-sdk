#!/usr/bin/env python3
"""Moves a repository that uses the SDK to a newer commit of it, if that concerns it.

    tools/follow.py SDK REV [--bump] [--message FILE]     run in the repository

SDK is a full clone of rosie-sdk, REV the commit to move to. The sections of the SDK are its
crates. The repository is moved when a crate that it uses for the device, itself or through
another crate, has changed between the commit it names and REV:

    crates/<name>/src, build.rs, Cargo.toml     that crate
    assets/                                     rosie-ui, which builds the icons and fonts in
    Cargo.toml, [workspace.dependencies]        the crates that name the dependency
    tests, examples, docs, workflows            nobody

--bump raises the last number of the version in app.toml and Cargo.toml, or runs ./bump.sh
where there is one. The message for the commit goes to FILE. Prints the sections; prints
nothing, and changes nothing, when there is no reason to move.
"""
import argparse, os, re, subprocess, sys, tomllib

URL = "https://github.com/tahuffman1s/rosie-sdk"
PIN = re.compile(r'(git = "%s", rev = ")([0-9a-f]+)(")' % re.escape(URL))
TUSCHE = re.compile(r'(git = "https://github.com/tahuffman1s/tusche", rev = ")([0-9a-f]+)(")')
DEVICE = "armv7-unknown-linux-musleabihf"


def out(*cmd, cwd=None):
    r = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)
    if r.returncode:
        sys.exit("%s\n%s" % (" ".join(cmd), r.stderr))
    return r.stdout


def section(path):
    p = path.split("/")
    if p[0] == "assets":
        return "rosie-ui"
    if p[0] == "crates" and len(p) > 2 and p[2] in ("src", "build.rs", "Cargo.toml"):
        return p[1]
    return None


def changed(sdk, old, new):
    """Crates of the SDK that are not the same at `new`."""
    files = out("git", "diff", "--name-only", "--no-renames", old, new, cwd=sdk).split("\n")
    found = {s for s in map(section, files) if s}
    if "Cargo.toml" in files:
        def shared(rev):
            return tomllib.loads(out("git", "show", rev + ":Cargo.toml", cwd=sdk))["workspace"]
        was, now = shared(old), shared(new)
        a, b = was.get("dependencies", {}), now.get("dependencies", {})
        names = {n for n in a.keys() | b.keys() if a.get(n) != b.get(n)}
        crates = [c for c in out("git", "ls-tree", "--name-only", new, "crates/", cwd=sdk).split() if c]
        for c in crates:
            text = out("git", "show", "%s:%s/Cargo.toml" % (new, c), cwd=sdk)
            if any(re.search(r"^%s\b" % re.escape(n), text, re.M) for n in names):
                found.add(c.split("/")[1])
        if was["package"].get("edition") != now["package"].get("edition"):
            found |= {c.split("/")[1] for c in crates}
    return found


def used():
    """Crates of the SDK in what this repository builds for the device."""
    tree = out("cargo", "tree", "--workspace", "--locked", "-e", "normal,build", "--target", DEVICE, "--prefix", "none", "--format", "{p}")
    return {l.split()[0] for l in tree.split("\n") if URL in l}


def rewrite(path, pattern, rev):
    text = open(path).read()
    new = pattern.sub(lambda m: m[1] + rev + m[3], text)
    if new != text:
        open(path, "w").write(new)


def bump():
    if os.access("bump.sh", os.X_OK):
        out("./bump.sh")
        return
    was = tomllib.load(open("app.toml", "rb"))["version"]
    a, b, c = was.split(".")
    for path in ("app.toml", "Cargo.toml"):
        text = open(path).read()
        text, n = re.subn(r'^version( *= *)"%s"' % re.escape(was), r'version\1"%s.%s.%d"' % (a, b, int(c) + 1), text, count=1, flags=re.M)
        if n != 1:
            sys.exit("%s does not have version %s" % (path, was))
        open(path, "w").write(text)


def main():
    a = argparse.ArgumentParser()
    a.add_argument("sdk")
    a.add_argument("rev")
    a.add_argument("--bump", action="store_true")
    a.add_argument("--message")
    a = a.parse_args()
    tomls = [f for f in out("git", "ls-files", "*Cargo.toml").split("\n") if f]
    pins = {m[2] for f in tomls for m in PIN.finditer(open(f).read())}
    if len(pins) != 1:
        sys.exit("this repository names %s commits of the SDK, not one" % (len(pins) or "no"))
    old = out("git", "rev-parse", pins.pop() + "^{commit}", cwd=a.sdk).strip()
    new = out("git", "rev-parse", a.rev + "^{commit}", cwd=a.sdk).strip()
    if old == new:
        return
    if subprocess.run(["git", "merge-base", "--is-ancestor", old, new], cwd=a.sdk).returncode:
        sys.exit("%s is not newer than %s" % (new, old))
    mine = sorted(used() & changed(a.sdk, old, new))
    if not mine:
        return
    tusche = TUSCHE.search(out("git", "show", new + ":Cargo.toml", cwd=a.sdk))
    for f in tomls:
        rewrite(f, PIN, new[:12])
        if tusche:
            rewrite(f, TUSCHE, tusche[2])
    if a.bump:
        bump()
    # Only what has to change in Cargo.lock: everything else stays at its version.
    out("cargo", "metadata", "--format-version", "1")
    if a.message:
        paths = ["crates/%s" % c for c in mine] + (["assets"] if "rosie-ui" in mine else []) + ["Cargo.toml"]
        log = out("git", "log", "--no-merges", "--format=- %s", "%s..%s" % (old, new), "--", *paths, cwd=a.sdk)
        with open(a.message, "w") as f:
            f.write("Rosie SDK %s: %s\n\n%s\n%s/compare/%s...%s\n" % (new[:7], ", ".join(mine), log, URL, old[:12], new[:12]))
    print(" ".join(mine))


main()
