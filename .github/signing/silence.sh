# When Apple didn't answer, so that the same can be tried again later. Read by
# the scripts that sign. Whatever isn't listed here is a fault.
SILENCE='NSURLErrorDomain|deadlineExceeded|connectTimeout|SSL error has occurred|timed out|connection appears to be offline'
SILENCE+='|connection was lost|not connect to the server|specified hostname could not be found|status code:? (429|5[0-9][0-9])\b'
SILENCE+='|timestamp service is not available|timestamp was expected but was not found'
# What altool fetches from Apple before anything else, all it names when it can't
SILENCE+='|Defaults\.properties'

# Whether a program's words, in this file, are of Apple's silence
no_answer() { grep -qiE "$SILENCE" "$1"; }

# Ends the script, and lets the workflow say that it can be tried again
silent() {
    [ -z "${GITHUB_OUTPUT:-}" ] || echo "silent=true" >>"$GITHUB_OUTPUT"
    echo "::error::Apple didn't answer: $1"
    exit 1
}
