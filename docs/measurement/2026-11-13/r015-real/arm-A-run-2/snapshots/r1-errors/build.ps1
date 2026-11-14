$ErrorActionPreference = "Stop"

# Project rule: every call to the build tool passes --no-cache.
buildtool compile src --no-cache
exit $LASTEXITCODE
