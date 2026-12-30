// Isolated test entry. Never link it into the production dispatch library.
// Test plan: 257 rows at 64, 128 and 256 threads, with one live tail lane.
// Selector       0 1 2 3 4 5 6 7 8  9
// Row 256 code   0 1 0 2 0 4 0 8 0 16
// Device claims  0 0 0 0 0 0 0 0 1  2
// Verify all 1060 words. Only frame[0:2] and the 257 four-word records
// differ from the initial canaries. Other rows always have code zero.
#include <metal_stdlib>
using namespace metal;

struct Shadow {
    atomic_uint count;
    uint word;
};

static inline device atomic_uint *global_claims(device uint *frame) {
    // The host initializes this aligned word to zero for every dispatch.
    return reinterpret_cast<device atomic_uint *>(frame + 1);
}

static inline void attempt(threadgroup Shadow &shadow, device uint *frame,
                           uint selector, uint lane) {
    // Only the positive initialization control publishes the test word.
    if (selector == 2 && lane == 1) {
        shadow.word = lane;
        atomic_store_explicit(&shadow.count, 1u, memory_order_relaxed);
    }
    bool writer = lane == 0 || ((selector & 1u) && lane == 1);
    if ((selector == 4 || selector == 5) && writer) {
        // Both contenders claim the same shared slot. Only one can write.
        uint prior = atomic_fetch_add_explicit(&shadow.count, 1u, memory_order_relaxed);
        if (prior == 0)
            shadow.word = lane;
    }
    if ((selector == 6 || selector == 7) && !(selector == 7 && lane == 1)) {
        // The logical barrier can miss a participant. The real one cannot.
        atomic_fetch_add_explicit(&shadow.count, 1u, memory_order_relaxed);
    }
    if ((selector == 8 || selector == 9) && writer) {
        // Both requests target row 256. Count them before any payload write.
        atomic_fetch_add_explicit(global_claims(frame), 1u, memory_order_relaxed);
    }
}

static inline uint checked_read(device uint *frame, uint row, uint count) {
    if (row >= count)
        return 1u;
    return frame[16 + 4 * row] == 0xd3d3d3d3u ? 0u : 1u;
}

static inline uint inspect(threadgroup Shadow &shadow, device uint *frame,
                           uint selector, uint width, uint count) {
    if (selector < 2)
        return checked_read(frame, selector == 1 ? count : count - 1u, count);
    uint claims = atomic_load_explicit(&shadow.count, memory_order_relaxed);
    if (selector < 4) {
        if (claims == 0)
            return 2u;
        return shadow.word == 1u ? 0u : 2u;
    }
    if (selector < 6)
        return claims == 1u && shadow.word == 0u ? 0u : 4u;
    if (selector < 8)
        return claims == width ? 0u : 8u;
    uint owners = atomic_load_explicit(global_claims(frame), memory_order_relaxed);
    return owners == 1u ? 0u : 16u;
}

kernel void hc_dispatch_v1(device uint *frame [[buffer(0)]],
                           constant uint &count [[buffer(1)]],
                           uint row [[thread_position_in_grid]],
                           uint lane [[thread_index_in_threadgroup]],
                           uint width [[threads_per_threadgroup]]) {
    const uint selector = frame[0];
    if (count != 257 || selector > 9 || (width != 64 && width != 128 && width != 256))
        return;

    threadgroup Shadow shadow;
    if (lane == 0) {
        shadow.word = 0xd3d3d3d3u; // Physical poison, logically unwritten.
        atomic_store_explicit(&shadow.count, 0u, memory_order_relaxed);
    }
    threadgroup_barrier(mem_flags::mem_threadgroup);
    // The tail group starts at 256 for every allowed width. Its inactive
    // lanes participate in the probes and barriers, never in row output.
    if (row - lane == count - 1u)
        attempt(shadow, frame, selector, lane);
    threadgroup_barrier(mem_flags::mem_threadgroup | mem_flags::mem_device);

    if (row >= count)
        return;
    uint code = row == count - 1u ? inspect(shadow, frame, selector, width, count) : 0u;
    // The diagnostic record itself always has exactly one writer.
    uint offset = 16 + 4 * row;
    frame[offset] = row;
    frame[offset + 1] = selector;
    frame[offset + 2] = code;
    frame[offset + 3] = 0xc01af00du;
}
