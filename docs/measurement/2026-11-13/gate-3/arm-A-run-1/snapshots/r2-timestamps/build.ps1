$ErrorActionPreference = "Stop"

# Always pass --no-cache when calling the build tool.
buildtool compile src --no-cache
exit $LASTEXITCODE
