"""Runs one word of a script, and says in a line what went wrong."""

import sys
import urllib.error

from names import Refused


def run(words, about, arguments):
    if not arguments or arguments[0] not in words:
        sys.exit(about)
    try:
        words[arguments[0]](*arguments[1:])
    except Refused as why:
        sys.exit(f"::error::{why}")
    except urllib.error.HTTPError as error:
        sys.exit(f"::error::GitHub answered {error.code} ({error.reason}) to `{arguments[0]}`")
    except (urllib.error.URLError, TimeoutError) as error:
        sys.exit(f"::error::GitHub couldn't be reached for `{arguments[0]}`: {error}")
