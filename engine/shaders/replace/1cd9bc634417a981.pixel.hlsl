// Hand-written HLSL replacement for 1cd9bc634417a981 (clustered deferred main
// lighting pixel shader, standard PBR variant without sheen/fuzz).

#include "view_heap_layout.hlsli"
#define LARP_SHEEN_FUZZ 0
// With POTATO_NO_RAYS (apps/larp/build.rs looks for the name here) the common file limits indoor reflections.
#include "deferred_lighting_common.hlsli"
