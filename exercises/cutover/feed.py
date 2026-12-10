"""Check a saved page of the contact feed and select the response for the rehearsal."""

import argparse
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROW_FIELDS = {"id", "name", "email", "company_id"}
PAGE_FIELDS = ("current_page", "per_page", "last_page", "total", "next_page_url")


def read_feed(source):
    return json.loads((HERE / f"{source}-feed.json").read_text(encoding="utf-8"))


def contact_rows(feed):
    rows = feed["data"]
    if not isinstance(rows, list):
        raise ValueError("data must be an array")
    identities = set()
    contacts = []
    for row in rows:
        if not isinstance(row, dict) or set(row) != ROW_FIELDS:
            raise ValueError("Each row needs exactly id, name, email and company_id")
        identity = row["id"]
        if type(identity) is not int or identity <= 0 or identity in identities:
            raise ValueError("Contact IDs must be positive and unique on this page")
        identities.add(identity)
        contacts.append((row["name"], row["email"], row["company_id"]))
    return contacts


def check():
    expected = read_feed("php")
    actual = read_feed("rust")
    try:
        if contact_rows(actual) != contact_rows(expected):
            print("Mismatch: North contacts or their order differ.")
            return 1
    except ValueError as error:
        print(f"Mismatch: {error}")
        return 1

    for field in PAGE_FIELDS:
        value = actual[field]
        if type(value) is not type(expected[field]) or value != expected[field]:
            print(f"Mismatch: {field} expected {expected[field]!r}, got {value!r}.")
            return 1
    print("Feed matches PHP for North.")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["check", "show"])
    args = parser.parse_args()
    try:
        if args.action == "check":
            return check()
        source = (HERE / "active-source").read_text(encoding="utf-8").strip()
        if source not in ("php", "rust"):
            raise ValueError("active-source must contain php or rust")
        response = (HERE / f"{source}-feed.json").read_text(encoding="utf-8")
        print(f"Serving {source.upper()} in this rehearsal.", file=sys.stderr)
        print(response, end="")
        return 0
    except (KeyError, OSError, TypeError, ValueError) as error:
        parser.exit(2, f"Cannot read rehearsal data: {error}\n")


if __name__ == "__main__":
    raise SystemExit(main())
