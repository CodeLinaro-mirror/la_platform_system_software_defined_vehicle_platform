/*
 * Copyright 2024 Google LLC
 *
 * Helper tool for reading and wiping the content of the /dev/open-dice0 device exposed by the
 * open-dice kernel driver.
 */

#include "android-base/errors.h"
#include "android-base/hex.h"
#include "android-base/result.h"
#include "android-base/unique_fd.h"

#include <fcntl.h>
#include <sys/mman.h>
#include <sys/types.h>
#include <unistd.h>

#include <iostream>

namespace {
using ::android::base::Error;
using ::android::base::HexString;
using ::android::base::Result;
using ::android::base::unique_fd;

enum class Command {
    Read,
    Wipe,
    PrintHelp,
};

Result<Command> parseCommand(int argc, char* argv[]) {
    if (argc > 2) {
        return Error() << "too many arguments";
    }
    if (argc < 2) {
        // default to PrintHelp
        return Command::PrintHelp;
    }
    if (strcmp(argv[1], "read") == 0) {
        return Command::Read;
    } else if (strcmp(argv[1], "wipe") == 0) {
        return Command::Wipe;
    } else if (strcmp(argv[1], "help") == 0) {
        return Command::PrintHelp;
    }

    return Error() << "unknown command";
}

void printHelpText() {
    std::cout <<
            R"(Usage: open-dice-device-tool [COMMAND]

Supported commands:
  read    read the content of the /dev/open-dice0 device
  wipe    wipe the content of the /dev/open-dice0 device
  help    print this help text
)";
}

void printErrorWithErrno(const std::string& message) {
    std::cout << message << ": " << std::strerror(errno) << std::endl;
}

}  // namespace

int main(int argc, char* argv[]) {
    const auto command = parseCommand(argc, argv);
    if (!command.ok()) {
        std::cout << "Invalid arguments: " << command.error() << std::endl << std::endl;
        printHelpText();
        return 1;
    }

    if (command.value() == Command::PrintHelp) {
        printHelpText();
        return 0;
    }

    unique_fd fd(open("/dev/open-dice0", O_RDWR));

    if (fd.get() == -1) {
        printErrorWithErrno("Failed to open /dev/open-dice0");
        return 1;
    }

    if (command.value() == Command::Read) {
        unsigned long size;
        if (read(fd.get(), &size, sizeof(unsigned long)) == -1) {
            printErrorWithErrno("Failed to read from /dev/open-dice0");
            return 1;
        }
        std::cout << "/dev/open-dice0 size: " << size << std::endl;

        const void* mmapResult = mmap(NULL, size, PROT_READ, MAP_PRIVATE, fd, 0);
        if (mmapResult == MAP_FAILED) {
            printErrorWithErrno("Failed to mmap /dev/open-dice0");
            return 1;
        }
        const auto data = reinterpret_cast<const char*>(mmapResult);
        std::cout << "/dev/open-dice0 content in hex:" << std::endl;
        std::cout << HexString(data, size) << std::endl;

        std::cout << "/dev/open-dice0 content as string:" << std::endl;
        std::cout << data << std::endl;
    } else if (command.value() == Command::Wipe) {
        if (write(fd.get(), NULL, 0) == -1) {
            printErrorWithErrno("Failed to write /dev/open-dice0");
            return 1;
        }
    }

    return 0;
}
