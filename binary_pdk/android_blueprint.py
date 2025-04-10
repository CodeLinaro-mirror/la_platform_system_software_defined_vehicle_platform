# Copyright 2025 Google LLC
from pathlib import Path
import re

def module_names_from_android_bp(android_bp: Path) -> list[str]:
    """This function extracts the name of all modules of the Android.bp file at the path.
        It does so, by applying the RegEx `^\\s*name: "(.*)` to each line in the file.
    """
    names = []
    android_bp_content_lines = android_bp.read_text(encoding="utf8").splitlines()
    for line in android_bp_content_lines:
        if (match := re.search(r'^\s+name:\s+"(?P<name>.*)",{0,1}\s*$', line)) != None:
            name = match.groupdict().get("name")
            if name:
                names.append(name)
    return names