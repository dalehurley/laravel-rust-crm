"""Compare the synthetic PHP contacts CSV with a Harbour CRM JSON export."""

import argparse
import csv
import json
from pathlib import Path


def index(rows):
    contacts = {}
    for row in rows:
        email = row["email"].strip().lower()
        name = row["name"].strip()
        if not email or not name:
            raise ValueError("Each row needs an email and a name")
        if email in contacts:
            raise ValueError(f"Duplicate email in fixture: {email}")
        contacts[email] = name
    return contacts


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("php_csv", type=Path)
    parser.add_argument("rust_json", type=Path)
    args = parser.parse_args()

    try:
        with args.php_csv.open(encoding="utf-8", newline="") as source:
            php = index(csv.DictReader(source))
        with args.rust_json.open(encoding="utf-8") as target:
            rows = json.load(target)
        if not isinstance(rows, list):
            raise ValueError("The Rust export must contain an array")
        rust = index(rows)
    except (KeyError, TypeError, AttributeError, ValueError, OSError) as error:
        parser.exit(2, f"Invalid fixture: {error}\n")

    missing = sorted(php.keys() - rust.keys())
    extra = sorted(rust.keys() - php.keys())
    changed = sorted(key for key in php.keys() & rust.keys() if php[key] != rust[key])

    for label, keys in [("Missing", missing), ("Extra", extra), ("Changed", changed)]:
        for key in keys:
            print(f"{label}: {key}")

    if missing or extra or changed:
        return 1

    print(f"Matched {len(php)} contact(s).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
