#!/usr/bin/env python3
"""Print the shell code of one named step of a workflow file, so that another
workflow can run the very same step instead of a copy.

    python3 -I scripts/workflow_step.py .github/workflows/ccrl-ladder.yml \
        'Build $[[ matrix.name ]]' [--set 'matrix.shard=0']

In the name, $[[ x ]] stands for ${{ x }}, which a workflow would fill in itself.
--set fills in a ${{ expression }}; any expression left over is an error.
"""
import re
import sys
import textwrap


def step(text, name):
    lines = text.splitlines(True)
    at = [i for i, l in enumerate(lines) if re.match(r" *- name: ", l) and l.split("- name: ", 1)[1].strip() == name]
    if len(at) != 1:
        sys.exit(f"{len(at)} steps named {name!r}")
    indent = lines[at[0]].index("-")
    block = []
    for line in lines[at[0] + 1:]:
        if line.strip() and len(line) - len(line.lstrip()) <= indent:
            break
        block.append(line)
    run = next(i for i, l in enumerate(block) if l.strip() == "run: |")
    return textwrap.dedent("".join(block[run + 1:]))


def main():
    path, name, rest = sys.argv[1], sys.argv[2].replace("$[[", "${{").replace("]]", "}}"), sys.argv[3:]
    with open(path, encoding="utf-8") as fh:
        body = step(fh.read(), name)
    for flag, pair in zip(rest[::2], rest[1::2]):
        if flag != "--set":
            sys.exit(f"unknown option {flag}")
        key, _, value = pair.partition("=")
        body = body.replace("${{ " + key + " }}", value)
    if "${{" in body:
        sys.exit("unfilled expression: " + body[body.index("${{"):][:60])
    print(body, end="")


if __name__ == "__main__":
    main()
