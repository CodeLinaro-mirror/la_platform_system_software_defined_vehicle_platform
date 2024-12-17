# Copyright 2024 Google LLC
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
