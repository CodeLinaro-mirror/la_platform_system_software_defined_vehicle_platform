/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

#include <optional>
#include <string>
#include <string_view>
#include <variant>

namespace android::sdv::rpc::srvconfig {

struct LocalConfig {
};

struct InetConfig {
    std::string address;
    unsigned port;
};

struct VsockConfig {
    unsigned port;
};

// TODO: this probably should not be exclusive, rather a struct with std::optional fields
typedef std::variant<LocalConfig, InetConfig, VsockConfig> Config;

std::optional<Config> getServiceConfig(std::string_view fqin);

}  // namespace android::sdv::rpc::srvconfig
