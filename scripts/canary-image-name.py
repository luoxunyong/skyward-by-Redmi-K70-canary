"""Print the Redmi K70 Canary image filename."""

import os
import tomllib
from datetime import datetime
from pathlib import Path
from zoneinfo import ZoneInfo

manifest = Path(__file__).resolve().parents[1] / "Cargo.toml"
with manifest.open("rb") as file:
    version = tomllib.load(file)["workspace"]["package"]["version"]

zone = ZoneInfo("Asia/Shanghai")
epoch = os.environ.get("SOURCE_DATE_EPOCH")
timestamp = datetime.now(zone) if epoch is None else datetime.fromtimestamp(int(epoch), zone)
build_number = int(os.environ["CANARY_BUILD_NUMBER"])
if build_number < 1:
    raise SystemExit("CANARY_BUILD_NUMBER must be a positive integer")
print(f"skyward-v{version}-{timestamp:%Y%m%d-%H%M%S}-{build_number}.img")
