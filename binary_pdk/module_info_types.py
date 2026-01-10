# Copyright (C) 2026 The Android Open Source Project
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.

import enum

from conf import IGNORED_CLASSES


class Variants(enum.IntFlag):
    """Strongly typed values for the `supported_variants` of the module-info.json
    file.
    """

    HOST = enum.auto()
    DEVICE = enum.auto()

    @staticmethod
    def get(types):
        my_type = Variants(0)
        if "DEVICE" in types:
            my_type |= Variants.DEVICE

        if "HOST" in types:
            my_type |= Variants.HOST

        return my_type


class Class(enum.Enum):
    """Strongly typed values for the `class` field of the module-info.json file."""

    APPS = "APPS"
    DYLIB_LIBRARIES = "DYLIB_LIBRARIES"
    ETC = "ETC"
    EXECUTABLES = "EXECUTABLES"
    FAKE = "FAKE"
    HEADER_LIBRARIES = "HEADER_LIBRARIES"
    JAVA_LIBRARIES = "JAVA_LIBRARIES"
    NATIVE_TESTS = "NATIVE_TESTS"
    PACKAGING = "PACKAGING"
    PROC_MACRO_LIBRARIES = "PROC_MACRO_LIBRARIES"
    RENDERSCRIPT_BITCODE = "RENDERSCRIPT_BITCODE"
    RLIB_LIBRARIES = "RLIB_LIBRARIES"
    ROBOLECTRIC = "ROBOLECTRIC"
    SHARED_LIBRARIES = "SHARED_LIBRARIES"
    STATIC_LIBRARIES = "STATIC_LIBRARIES"

    def is_ignored(self):
        return self.value in IGNORED_CLASSES
