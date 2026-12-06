from pathlib import Path
import re
import subprocess


ROOT = Path(__file__).resolve().parent.parent

CASES = {
    "broken-parser.eta": 2,
    "broken-types.eta": 3,
    "broken-conditions.eta": 5,
    "broken-mixed.eta": 2,
    "broken-assignment.eta": 1,
    "broken-top-level.eta": 2,
    "broken-lexical.eta": 3,
    "broken-alignment.eta": 1,
    "broken-eof.eta": 2,
    "broken-nested.eta": 2,
}


def main():
    report = []
    failures = 0

    for filename, expected_count in CASES.items():
        path = ROOT / filename
        report.append(f"===== {filename} =====\n")

        if not path.is_file():
            message = f"FAIL {filename}: file missing"
            print(message)
            report.append(message + "\n")
            failures += 1
            continue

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
                cwd=ROOT,
                capture_output=True,
                text=True,
                encoding="utf-8",
                errors="replace",
                timeout=30,
            )
        except subprocess.TimeoutExpired:
            message = f"FAIL {filename}: exceeded 30 seconds"
            print(message)
            report.append(message + "\n")
            failures += 1
            continue

        actual_count = len(
            re.findall(r"^error:", result.stdout, flags=re.MULTILINE)
        )

        passed = result.returncode != 0 and actual_count == expected_count
        status = "PASS" if passed else "FAIL"

        message = (
            f"{status} {filename}: "
            f"{actual_count}/{expected_count} diagnostics, "
            f"exit code {result.returncode}"
        )

        print(message)
        report.append(result.stdout)
        report.append(result.stderr)
        report.append(message + "\n\n")

        if not passed:
            failures += 1

    report_path = ROOT / "diagnostics-after.txt"
    report_path.write_text("".join(report), encoding="utf-8")

    print(f"\nReport saved to {report_path}")
    print(f"{len(CASES) - failures}/{len(CASES)} cases passed")

    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
