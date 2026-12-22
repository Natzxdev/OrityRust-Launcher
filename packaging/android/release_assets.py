#!/usr/bin/env python3
# Copyright © 2026 Modification by Natzxdev and Ority team (https://github.com/Natzxdev/OrityRust-Launcher) from OrityRust (https://github.com/Natzxdev/OrityRust-Launcher).
# Licensed under the PolyForm Shield License 1.0.0 with the Starling Additional Terms (see LICENSE); code that predates that licence stays MIT (see LICENSES/).
# Copyright (c) 2026 Natzxdev and Ority team. Modifications to OrityRust (https://github.com/Natzxdev/OrityRust-Launcher).
# Licensed under the PolyForm Shield License 1.0.0 with the Starling Additional Terms (see LICENSE); code that predates that licence stays MIT (see LICENSES/).
"""Require every architecture APK before creating the release's shared assets."""
import argparse
from pathlib import Path

from build_apk import ROOT, TARGETS, zip_folder


def prepare(folder, version, visuals):
    version = version.removeprefix("v")
    missing = [abi for abi in TARGETS if not (folder / f"orityrust-{version}-{abi}.apk").is_file()]
    if missing:
        raise ValueError("Missing release APKs: " + ", ".join(missing))
    zip_folder(visuals, folder / "OrityRustVisuals.zip")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--version", required=True)
    parser.add_argument("--output", type=Path, default=ROOT / "target/android")
    args = parser.parse_args()
    try:
        prepare(args.output, args.version, ROOT / "packaging/shaderpacks/orityrust-visuals")
    except ValueError as error:
        parser.exit(1, str(error) + "\n")
