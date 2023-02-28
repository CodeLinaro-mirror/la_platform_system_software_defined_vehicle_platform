#include <fstream>
#include <iostream>

#include "include/sdvconfigreader/sdvconfigreader.h"

void readVmService(VmConfig* vmConfig, Json::Value service) {
    Service vmService;

    vmService.fqin = service["fqin"].asString();
    vmService.port = service["port"].asInt();

    vmConfig->services.push_back(vmService);
}

std::vector<VmConfig> readConfig(std::string configFile) {
   std::ifstream file(configFile);
   Json::Value jsonConfig;
   file >> jsonConfig;
   std::vector<VmConfig> vmConfigs;

   for (auto vm: jsonConfig) {
    VmConfig vmConfig;
    int cid = vm["CID"].asInt();
    vmConfig.cid = cid;
    for (const auto& service: vm["Services"]) {
        readVmService(&vmConfig, service);
    }
    vmConfigs.push_back(vmConfig);
   }
   return vmConfigs;
}
