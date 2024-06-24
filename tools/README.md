<!-- Copyright 2024 Google LLC -->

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
