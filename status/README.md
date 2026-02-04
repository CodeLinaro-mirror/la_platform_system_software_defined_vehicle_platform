<!--
  Copyright (C) 2026 The Android Open Source Project

  Licensed under the Apache License, Version 2.0 (the "License");
  you may not use this file except in compliance with the License.
  You may obtain a copy of the License at

      http://www.apache.org/licenses/LICENSE-2.0

  Unless required by applicable law or agreed to in writing, software
  distributed under the License is distributed on an "AS IS" BASIS,
  WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
  See the License for the specific language governing permissions and
  limitations under the License.
-->

# SDV Error APIs

This repo provides the SDV Error APIs in the following languages:
* C: `ASDV_Status`;
* C++: `SdvStatus`, `SdvStatusOr`;
* Rust: `SdvStatus`, `SdvResult`.

The C APIs are ABI-stable; and the C++ and Rust APIs are ABI-unstable wrappers
of the C APIs.
