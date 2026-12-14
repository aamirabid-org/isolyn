#!/usr/bin/env python3
"""Print the shell commands an example README documents, so CI runs them verbatim.

A README marks each runnable block with an HTML comment on the line before
its fence:

    <!-- verify: NAME -->
    ```sh
    ...
    ```

Usage: readme-commands.py README NAME. Prints every block marked NAME, in
order, and exits 1 if there is none, so a README cannot silently lose the
commands CI is meant to run.
"""

import re
import sys

BLOCK = re.compile(r"^<!-- verify: ([a-z0-9-]+) -->\n```sh\n(.*?)^```$", re.M | re.S)


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    path, name = sys.argv[1:]
    with open(path, encoding="utf-8") as readme:
        blocks = [body for label, body in BLOCK.findall(readme.read()) if label == name]
    if not blocks:
        sys.exit(f"{path}: no block marked 'verify: {name}'")
    sys.stdout.write("".join(blocks))


if __name__ == "__main__":
    main()
