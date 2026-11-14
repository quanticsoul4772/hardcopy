$ErrorActionPreference = "Stop"

buildtool compile src --no-cache
exit $LASTEXITCODE
