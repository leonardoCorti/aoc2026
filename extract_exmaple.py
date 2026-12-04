#!/usr/bin/env -S  uv run --script
# /// script
# requires-python = ">=3.13"
# dependencies = [
#     "ollama>=0.6.4",
#     "pyperclip>=1.11.0",
# ]
# ///


# def main() -> None:
#     print("Hello from extract_exmaple.py!")
#
#
# if __name__ == "__main__":
#     main()
#

import json
import sys

import ollama
import pyperclip

MODEL = "gemma4:e2b"


def extract_example():
    # Read Advent of Code puzzle from clipboard
    puzzle_text = pyperclip.paste()

    if not puzzle_text.strip():
        print("Clipboard is empty!")
        sys.exit(1)

    prompt = f"""
You are an expert Advent of Code puzzle parser.

Analyze the following Advent of Code puzzle description.

Extract the example input and its corresponding expected output.

Return JSON with this structure:

{{
    "example_input": "the exact example input",
    "expected_result": "the expected output",
}}

Rules:
- Extract the example explicitly provided in the puzzle.
- Preserve whitespace and newlines in example_input.
- Calculate expected results according to the puzzle rules.
- If multiple examples exist, include all of them.
- Do not invent examples.
- If an expected result cannot be determined, use null.
- Return ONLY valid JSON, without Markdown.

Advent of Code puzzle:

{puzzle_text}
"""

    response = ollama.chat(
        model=MODEL,
        messages=[{"role": "user", "content": prompt}],
        format="json",
        options={"temperature": 0},
    )

    result = response.message.content

    if result is None:
        raise ValueError("Ollama returned an empty response")
    # Validate and pretty-print JSON
    parsed = json.loads(result)

    print(json.dumps(parsed, indent=4, ensure_ascii=False))

    return parsed


if __name__ == "__main__":
    extract_example()
