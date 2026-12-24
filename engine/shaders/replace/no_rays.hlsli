// A ray that never hits, in the place of `RayQuery`, for cards without ray tracing (`LARP_RT_OFF`).
// The build compiles the replacements that trace a second time with this file in front (apps/larp/build.rs,
// `target/shader-replace-no-rays/`): the compiler then removes the walk and the structures it would read,
// and what is left is the program's own path for a miss. (Written for Potato, 2026-12-25.)
#ifndef POTATO_NO_RAYS
#define POTATO_NO_RAYS
template <uint Flags>
struct PotatoNoRay
{
    void TraceRayInline(RaytracingAccelerationStructure s, uint flags, uint mask, RayDesc ray) {}
    bool Proceed() { return false; }
    void Abort() {}
    void CommitNonOpaqueTriangleHit() {}
    uint CommittedStatus() { return COMMITTED_NOTHING; }
    uint CandidateType() { return CANDIDATE_NON_OPAQUE_TRIANGLE; }
    float CommittedRayT() { return 0.0; }
    float CandidateTriangleRayT() { return 0.0; }
    uint CommittedInstanceIndex() { return 0u; }
    uint CandidateInstanceIndex() { return 0u; }
    uint CommittedInstanceID() { return 0u; }
    uint CandidateInstanceID() { return 0u; }
    uint CommittedInstanceContributionToHitGroupIndex() { return 0u; }
    uint CandidateInstanceContributionToHitGroupIndex() { return 0u; }
    uint CommittedGeometryIndex() { return 0u; }
    uint CandidateGeometryIndex() { return 0u; }
    uint CommittedPrimitiveIndex() { return 0u; }
    uint CandidatePrimitiveIndex() { return 0u; }
    float2 CommittedTriangleBarycentrics() { return float2(0.0, 0.0); }
    float2 CandidateTriangleBarycentrics() { return float2(0.0, 0.0); }
    bool CommittedTriangleFrontFace() { return true; }
    bool CandidateTriangleFrontFace() { return true; }
    float3x4 CommittedObjectToWorld3x4() { return (float3x4)0; }
    float4x3 CommittedObjectToWorld4x3() { return (float4x3)0; }
    float3x4 CandidateObjectToWorld3x4() { return (float3x4)0; }
    float3x4 CommittedWorldToObject3x4() { return (float3x4)0; }
    float3x4 CandidateWorldToObject3x4() { return (float3x4)0; }
};
#define RayQuery PotatoNoRay
#endif
