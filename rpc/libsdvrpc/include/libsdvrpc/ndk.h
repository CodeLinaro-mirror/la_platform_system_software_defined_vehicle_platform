/*
 * Copyright (C) 2023 Google Inc. All Rights Reserved.
 */

#pragma once

#include <android/binder_ibinder.h>

// TODO: comments

__BEGIN_DECLS

void ASDVaddService(AIBinder* service, const char* fqin);

AIBinder* ASDVgetService(const char* fqin);

void ASDVsetAutoThreadPool(bool enabled);

__END_DECLS
