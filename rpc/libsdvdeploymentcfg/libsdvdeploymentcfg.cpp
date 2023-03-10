// Copyright 2023 Google LLC

#include <libsdvdeploymentcfg/libsdvdeploymentcfg.h>

#include <json/json.h>

#include <fstream>

// TODO(b/270471425): describe json format

namespace android::sdv::deploymentcfg {

static Service readVmService(Json::Value service) {
    Service vmService;

    vmService.fqin = service["fqin"].asString();
    vmService.port = service["port"].asInt();

    return vmService;
}

std::vector<VmConfig> readConfig(std::string_view configFile) {
    std::ifstream file(configFile);
    Json::Value jsonConfig;
    file >> jsonConfig;
    std::vector<VmConfig> vmConfigs;

    for (const auto& vm: jsonConfig) {
        VmConfig vmConfig;
        vmConfig.cid = vm["CID"].asInt();
        for (const auto& service: vm["Services"]) {
            vmConfig.services.push_back(readVmService(service));
        }
        vmConfigs.push_back(vmConfig);
    }
    return vmConfigs;
}

}  // namespace android::sdv::deploymentcfg
