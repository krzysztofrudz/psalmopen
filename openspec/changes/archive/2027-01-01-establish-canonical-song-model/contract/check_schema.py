"""Replay structural and N1 fixtures with a local Draft 2020-12 validator."""

import json
import re
from pathlib import Path

from jsonschema import Draft202012Validator


ROOT = Path(__file__).resolve().parent
PLAIN_INTEGER = re.compile(r"0|-?[1-9][0-9]*")


def load(name):
    return json.loads((ROOT / name).read_text(encoding="utf-8"))


def classify_wire(source, token, validator):
    # Check the same literal injected into the source before json.loads loses its spelling.
    if not PLAIN_INTEGER.fullmatch(token):
        return "wire"
    return "valid" if validator.is_valid(json.loads(source)) else "schema"


def main():
    schema = load("song.schema.json")
    Draft202012Validator.check_schema(schema)
    validator = Draft202012Validator(schema)
    cases = load("cases.json")
    for case in cases:
        example = load(f"examples/{case['example']}.json")
        for path, value in case["set"].items():
            parts = [int(key) if key.isdecimal() else key for key in path.split(".")]
            parent = example
            for key in parts[:-1]:
                parent = parent[key]
            parent[parts[-1]] = value
        assert validator.is_valid(example) == (case["expect"] != "schema"), case["name"]

    personal = (ROOT / "examples/personal.json").read_text(encoding="utf-8").rstrip()
    assert personal.endswith("}")
    wire_cases = load("wire-cases.json")
    for case in wire_cases:
        token = case["token"]
        source = personal[:-1] + ', "music": { "capo": ' + token + " } }"
        assert classify_wire(source, token, validator) == case["expect"], token
        if token in {"0.0", "1e0"}:
            assert validator.is_valid(json.loads(source)), token

    for music in (["G", 0], {"key": "G", "capo": None}, {"capo": True}):
        source = json.loads(personal)
        source["music"] = music
        assert not validator.is_valid(source), music

    print(f"Draft 2020-12: {len(cases)} structural and {len(wire_cases)} wire cases passed")


if __name__ == "__main__":
    main()
