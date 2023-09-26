/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

#pragma once

__BEGIN_DECLS

/**
 * Registration token received from SDV Service Discovery used to register SDV service.
 *
 * This structure is meant to be constructed by SDV Service Discovery daemon (different process),
 * not manually.
 */
struct ASDV_RegistrationToken;
typedef struct ASDV_RegistrationToken ASDV_RegistrationToken;

/**
 * Service identity description received from SDV Service Discovery used to fetch SDV service.
 *
 * This structure is meant to be constructed by SDV Service Discovery daemon (different process),
 * not manually.
 */
struct ASDV_ServiceIdentity;
typedef struct ASDV_ServiceIdentity ASDV_ServiceIdentity;

ASDV_RegistrationToken* _Nonnull ASDV_RegistrationToken_create(  //
        const ASDV_ServiceIdentity* _Nonnull id, AIBinder* _Nonnull token) __INTRODUCED_IN(35);
void ASDV_RegistrationToken_destroy(ASDV_RegistrationToken* _Nullable regToken) __INTRODUCED_IN(35);

// TODO: can any of names be null?
ASDV_ServiceIdentity* _Nonnull ASDV_ServiceIdentity_create(
        int64_t sid, const uint8_t* _Nonnull key, size_t key_len, const char* _Nonnull vm_name,
        const char* _Nonnull package_name, const char* _Nonnull service_name,
        const char* _Nonnull instance_name) __INTRODUCED_IN(35);
void ASDV_ServiceIdentity_destroy(ASDV_ServiceIdentity* _Nullable identity) __INTRODUCED_IN(35);

__END_DECLS
