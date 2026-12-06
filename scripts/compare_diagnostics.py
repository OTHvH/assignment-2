from pathlib import Path
import shutil
import subprocess
import tempfile

from check_diagnostics import CASES, ROOT


BASELINE_URL = "https://github.com/dtk1/Assignment-1.git"
BASELINE_REF = "d5be67446d7bcddf755827c63c38c33f48d87c52"


def build(project):
    subprocess.run(
        ["cargo", "build", "--bin", "rwetac"],
        cwd=project,
        check=True,
    )


def capture(project, filename):
    command = [
        "cargo",
        "run",
        "--quiet",
        "--bin",
        "rwetac",
        "--",
        "--validate",
        filename,
    ]

    try:
        result = subprocess.run(
            command,
            cwd=project,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=30,
        )
    except subprocess.TimeoutExpired:
        return "timeout", "Execution exceeded 30 seconds.\n"

    return result.returncode, result.stdout + result.stderr


def main():
    for filename in CASES:
        if not (ROOT / filename).is_file():
            raise SystemExit(f"Missing fixture: {filename}")

    print("Building the current compiler")
    build(ROOT)

    report = [
        "# Diagnostic output comparison\n\n",
        f"Baseline repository: {BASELINE_URL}\n\n",
        f"Baseline revision: `{BASELINE_REF}`\n\n",
        "Both versions were run with `--validate`.\n\n",
    ]

    with tempfile.TemporaryDirectory(prefix="eta-baseline-") as directory:
        baseline = Path(directory) / "compiler"

        print("Downloading the baseline")
        subprocess.run(
            ["git", "clone", "--quiet", "--no-checkout", BASELINE_URL, str(baseline)],
            check=True,
        )

        subprocess.run(
            ["git", "checkout", "--quiet", "--detach", BASELINE_REF],
            cwd=baseline,
            check=True,
        )

        for filename in CASES:
            shutil.copyfile(ROOT / filename, baseline / filename)

        print("Building the baseline compiler")
        build(baseline)

        for filename in CASES:
            print(f"Comparing {filename}")

            before_exit, before = capture(baseline, filename)
            after_exit, after = capture(ROOT, filename)
            source = (ROOT / filename).read_text(encoding="utf-8")

            report.append(f"## {filename}\n\n")
            report.append(f"### Input\n\n```eta\n{source}\n```\n\n")

            report.append(f"### Before\n\nExit status `{before_exit}`\n\n")
            report.append(f"```text\n{before}\n```\n\n")

            report.append(f"### After\n\nExit status `{after_exit}`\n\n")
            report.append(f"```text\n{after}\n```\n\n")

    output = ROOT / "diagnostics-comparison.md"
    output.write_text("".join(report), encoding="utf-8")

    print(f"Comparison saved to {output}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
