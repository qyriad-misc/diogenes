// ENVIRONMENT SMOKE TEST, not product code.
#pragma once

#ifdef __cplusplus
extern "C" {
#endif

/// Runs the whole smoke-test application and returns its exit code.
/// `argv` must stay valid for the duration of the call (QApplication keeps
/// pointers into it).
int diogenes_smoke_kde_run(int argc, char **argv);

#ifdef __cplusplus
}
#endif
