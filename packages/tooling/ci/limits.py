import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]

ROOT_ENTRIES = {
    "apps", "packages", ".github", ".git", ".gitignore", ".gitattributes", ".editorconfig",
    ".oxlintrc.json", ".prettierrc.json", ".prettierignore", "Cargo.toml", "Cargo.lock",
    "clippy.toml", "package.json", "pnpm-lock.yaml", "pnpm-workspace.yaml", "tsconfig.json",
    "LICENSE", "README.md", "target", "node_modules", "_work",
}

PACKAGE_GLOBS = ("apps/*", "packages/*")
CODE_PACKAGE_GLOBS = (
    "apps/demo",
    "apps/counter",
    "apps/counter-preact",
    "apps/counter-solid",
    "apps/gallery",
    "apps/gallery-vue",
    "apps/host-cpp",
    "apps/host-rust",
    "apps/hud",
    "apps/inventory",
    "apps/inventory-vue",
    "apps/list",
    "apps/menu",
    "apps/settings",
    "apps/shop",
    "packages/orion-*",
)
README_SECTIONS = ("## Public files",)
CODE_README_SECTIONS = ("## Public files", "## Diagram")

CODE_SUFFIXES = {".rs", ".ts", ".tsx", ".js", ".mjs", ".py", ".sh", ".cpp", ".hpp"}
FILE_WARN_LINES = 300
FILE_ERROR_LINES = 500

BANNED_NAMES = {"manager", "managers", "helper", "helpers", "util", "utils", "misc", "common"}
SKIPPED_DIRS = {"node_modules", "target", "dist", "wasm", ".vitepress", ".git", "_work"}

MESSAGES = {
    "root_entry": "unexpected entry at the repository root",
    "readme_missing": "package has no README.md",
    "readme_title": "README.md must start with a '# ' title",
    "readme_section": "README.md lacks the section '{}'",
    "src_missing": "code package has no src/ folder",
    "file_long": "file has {} lines (limit {})",
    "banned_name": "name '{}' says nothing about what the file does",
}


def expand(globs):
    return sorted({path for pattern in globs for path in ROOT.glob(pattern) if path.is_dir()})


def source_files():
    for path in ROOT.rglob("*"):
        relative = path.relative_to(ROOT)
        if SKIPPED_DIRS.intersection(relative.parts) or not path.is_file():
            continue
        if relative.parts[0] in ("apps", "packages"):
            yield path


def check_root(report):
    for entry in sorted(ROOT.iterdir()):
        if entry.name not in ROOT_ENTRIES:
            report("error", entry, MESSAGES["root_entry"])


def check_packages(report):
    code_packages = set(expand(CODE_PACKAGE_GLOBS))
    for package in expand(PACKAGE_GLOBS):
        readme = package / "README.md"
        if not readme.is_file():
            report("error", package, MESSAGES["readme_missing"])
            continue
        text = readme.read_text(encoding="utf-8")
        if not text.startswith("# "):
            report("error", readme, MESSAGES["readme_title"])
        sections = CODE_README_SECTIONS if package in code_packages else README_SECTIONS
        for section in sections:
            if f"\n{section}\n" not in text:
                report("error", readme, MESSAGES["readme_section"].format(section))
        if package in code_packages and not (package / "src").is_dir():
            report("error", package, MESSAGES["src_missing"])


def check_files(report):
    for path in source_files():
        stem = path.stem.lower().replace("-", "_")
        for word in stem.split("_"):
            if word in BANNED_NAMES:
                report("error", path, MESSAGES["banned_name"].format(word))
        if path.suffix not in CODE_SUFFIXES:
            continue
        lines = len(path.read_text(encoding="utf-8").splitlines())
        if lines > FILE_ERROR_LINES:
            report("error", path, MESSAGES["file_long"].format(lines, FILE_ERROR_LINES))
        elif lines > FILE_WARN_LINES:
            report("warning", path, MESSAGES["file_long"].format(lines, FILE_WARN_LINES))


def main():
    errors = []

    def report(level, path, message):
        print(f"{path.relative_to(ROOT)}: {level}: {message}")
        if level == "error":
            errors.append(path)

    for check in (check_root, check_packages, check_files):
        check(report)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
