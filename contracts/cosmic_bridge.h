#ifndef COSMIC_DOTNET_BRIDGE_H
#define COSMIC_DOTNET_BRIDGE_H

/* Pre-alpha ABI v0.1. See docs/interop.md. */
#include <stdint.h>
#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

#define COSMIC_ABI_VERSION UINT32_C(0x00000001)
typedef uint64_t cosmic_session_t; /* opaque ID, never a pointer, 0 invalid */
typedef int32_t cosmic_status_t;
#define COSMIC_OK              INT32_C(0)
#define COSMIC_E_INVALID_ARG  (-INT32_C(1))
#define COSMIC_E_VERSION      (-INT32_C(2))
#define COSMIC_E_STATE        (-INT32_C(3))
#define COSMIC_E_QUEUE_FULL   (-INT32_C(4))
#define COSMIC_E_PROTOCOL     (-INT32_C(5))
#define COSMIC_E_INTERNAL     (-INT32_C(6))
#define COSMIC_E_LIMIT        (-INT32_C(7))
#define COSMIC_E_CALLBACK     (-INT32_C(8))

/* C calling convention. Only UI thread, no unwinding. Buffer borrowed
 * only for this call. Return COSMIC_OK on success, error to stop runtime.
 * context is opaque to native. */
typedef cosmic_status_t (*cosmic_event_fn)(
    void *context, const uint8_t *data, size_t len);

uint32_t cosmic_get_abi_version(void);

/* For a valid output pointer, the out handle is set to 0 on failure.
 * app_id is borrowed UTF-8. M1 selects a compiled-in app identity.
 * Callback and context are retained through destroy. */
cosmic_status_t cosmic_create(
    const uint8_t *app_id, size_t app_id_len,
    cosmic_event_fn callback, void *context, cosmic_session_t *out_session);

/* Queue-only, copies buffer before returning; OK means accepted, not committed.
 * One initial batch may be submitted before run. */
cosmic_status_t cosmic_submit(
    cosmic_session_t session, const uint8_t *data, size_t len);

/* Called once on actual main thread; blocks until loop stops. */
cosmic_status_t cosmic_run(cosmic_session_t session);

/* Thread-safe, queue-only. Emits a coalescible Wake event. */
cosmic_status_t cosmic_wake(cosmic_session_t session);

/* Thread-safe; idempotent while running/stopping. Does not wait. */
cosmic_status_t cosmic_request_stop(cosmic_session_t session);

/* Only before run or after it has completely returned; no future callbacks. */
cosmic_status_t cosmic_destroy(cosmic_session_t session);

#ifdef __cplusplus
}
#endif
#endif
