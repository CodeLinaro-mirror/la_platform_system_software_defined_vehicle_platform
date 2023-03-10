/*
 * Copyright 2023 Google LLC
 */

#include <optional>
#include <string>
#include <string_view>
#include <vector>

namespace android::sdv::deploymentcfg {

struct Service {
    std::string fqin;
    unsigned port;
};

struct VmConfig {
    unsigned cid;
    std::vector<Service> services;
};

void setServiceConfigFile(std::string_view configFile);
std::vector<VmConfig> getAllVmsConfig();
std::optional<Service> getServiceConfig(std::string_view fqin);

}  // namespace android::sdv::deploymentcfg
