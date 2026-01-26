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

# Formatting

`pre-commit` hook formats the following set of files automatically

- .rs (rust code files)
- .aidl files
- .bp files (android build files)

when `git commit` command is run.

## Installation

Hook needs to be installed in every git repository separately.
To install it use one of the instructions below depending on the repository.
Run the script in the same folder where pre-commit hook script is stored.

*core_services*: `cp -i pre-commit ../../core_services/.git/hooks`

*telemetry*: `cp -i pre-commit ../../telemetry/.git/hooks`

*automotive_services*: `cp -i pre-commit ../../automotive_services/.git/hooks`

*platform*: `cp -i pre-commit ../.git/hooks`

*BEWARE*: these commands will overwrite existing pre-commit hook!
If you already have some custom pre-commit hook then this commands shouldn't be used
but the content of the script can be added to existing pre-commit hook.

## Removal

To remove the hook, run the following command depending on
the repository in question. This command need to be run in the root
folder of the repository in question.

Taking core_services repository as example

```bash
cd core_services
rm .git/hooks/pre-commit
```
