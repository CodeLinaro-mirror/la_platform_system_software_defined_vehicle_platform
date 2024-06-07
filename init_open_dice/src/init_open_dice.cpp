/*
 * Copyright 2024 Google LLC
 *
 * Init open-dice is responsible for consuming and wiping the content of the open-dice device which
 * contains the DICE chain and CDI secrets of the Android high level operating system, and pass it
 * to Service Discovery.
 */

#include "android-base/unique_fd.h"

#include <fcntl.h>
#include <sys/mman.h>
#include <sys/types.h>
#include <unistd.h>

#include <iostream>

namespace {
using ::android::base::unique_fd;

const std::string kLogPrefix = "init open-dice: ";

void printErrorWithErrno(const std::string& message) {
    std::cerr << kLogPrefix << message << ": " << std::strerror(errno) << std::endl;
}

}  // namespace

int main(int /*argc*/, char* /*argv*/[]) {
    const std::string kOpenDiceDevice = "/dev/open-dice0";

    // This program runs early in the (second stage) init phase when logd is not available yet.
    // This, it logs to stdio which is redirected to kmesg by the init service config.
    std::cout << kLogPrefix << "Opening " << kOpenDiceDevice << std::endl;

    unique_fd fd(open(kOpenDiceDevice.c_str(), O_RDWR));

    if (fd.get() == -1) {
        printErrorWithErrno("Failed to open " + kOpenDiceDevice);
        return errno;
    }

    unsigned long size;
    if (read(fd.get(), &size, sizeof(unsigned long)) == -1) {
        printErrorWithErrno("Failed to read from " + kOpenDiceDevice);
        return errno;
    }
    std::cout << kLogPrefix << kOpenDiceDevice << " size: " << size << std::endl;

    const void* mmapResult = mmap(NULL, size, PROT_READ, MAP_PRIVATE, fd, 0);
    if (mmapResult == MAP_FAILED) {
        printErrorWithErrno("Failed to mmap " + kOpenDiceDevice);
        return errno;
    }
    const auto data = reinterpret_cast<const char*>(mmapResult);

    std::cout << kLogPrefix << kOpenDiceDevice << " content as string:" << std::endl;
    std::cout << kLogPrefix << data << std::endl;

    if (write(fd.get(), NULL, 0) == -1) {
        printErrorWithErrno("Failed to wipe " + kOpenDiceDevice);
        return errno;
    }

    std::cout << kLogPrefix << kOpenDiceDevice << " wiped";

    return 0;
}
