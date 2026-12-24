// The only symbols the Swift side may call (a reduced decision 0006 D6.3).
// The implementation is in Rust: s3-intents/src/main.rs.
#ifndef DIOGENES_SPIKE_INTENTS_H
#define DIOGENES_SPIKE_INTENTS_H

#include <stddef.h>
#include <stdint.h>

// UTF-8 for text, file-system representation for paths. Never NUL-terminated.
typedef struct {
    const uint8_t *ptr;
    size_t len;
} DiogenesSpikeBytes;

// 0 completed, 1 failed, 2 cancelled, 3 unknown verb, 4 bad arguments.
typedef uint32_t DiogenesSpikeIntentStatus;

// Called exactly once, from any thread. `result` and `message` are valid only
// for the duration of the call.
typedef void (*DiogenesSpikeIntentCompleted)(void *context,
                                             DiogenesSpikeIntentStatus status,
                                             DiogenesSpikeBytes result,
                                             DiogenesSpikeBytes message);

// Callable from any thread. Returns without blocking. `verb` and `argument`
// are read before it returns.
void diogenes_spike_intents_invoke(DiogenesSpikeBytes verb,
                                   DiogenesSpikeBytes argument,
                                   void *context,
                                   DiogenesSpikeIntentCompleted completed);

uint32_t diogenes_spike_intents_abi_version(void);

#endif
