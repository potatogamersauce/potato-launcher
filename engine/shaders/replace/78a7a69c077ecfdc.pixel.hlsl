// Hand-written HLSL replacement for 78a7a69c077ecfdc (clustered deferred main
// lighting pixel shader, sheen/fuzz cloth and hair variant).

#include "view_heap_layout.hlsli"
#define LARP_SHEEN_FUZZ 1
// With POTATO_NO_RAYS (apps/larp/build.rs looks for the name here) the common file limits indoor reflections.
#include "deferred_lighting_common.hlsli"
