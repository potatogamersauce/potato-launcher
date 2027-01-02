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

// Soft light indoors. There the title has nothing but traced light for what no lamp reaches: with every ray missing it is
// exactly zero, and rooms are black. The flag is bit 3 of the G-buffer's material word: surfaces inside buildings, which get no
// sky. The strength is in the units of the picture before tone mapping (the exposure is in it), so a room looks the same by day
// and by night, and the camera no longer opens up until windows are white. Outdoors nothing changes.
#ifndef POTATO_INDOOR
#define POTATO_INDOOR 0.13
#endif
float3 potato_indoor(bool indoors, float3 n, float ao)
{
    return indoors ? float3(1.03, 1.0, 0.96) * (POTATO_INDOOR * (1.0 + 0.2 * n.z) * ao) : float3(0.0, 0.0, 0.0);
}

// A reflection's ray that misses shows the sky, also in a room without a window: indoors no mirror image is brighter than the
// room's soft light. `exposure` takes the light into the picture's units.
float3 potato_indoor_mirror(bool indoors, float3 light, float exposure)
{
    float seen = max(max(light.x, light.y), light.z) * exposure;
    return indoors && seen > POTATO_INDOOR * 1.3 ? light * (POTATO_INDOOR * 1.3 / seen) : light;
}

// Roughness-aware non-RT specular IBL limiter: smooth glass, water and car paint (rough < 0.25) keep sharp sky reflections,
// while rough skin, hair and clothing (rough >= 0.25..0.70) fade missed sky reflections down toward local diffuse light both
// outdoors in shade and indoors, preventing oily/plastic character glare when ray tracing is off.
float3 potato_no_ray_spec(bool indoors, float3 spec_sc, float3 diff_sc, float rough, float exposure)
{
    float3 s = potato_indoor_mirror(indoors, spec_sc, exposure);
    float t = smoothstep(0.25, 0.70, rough);
    float seen = max(max(s.x, s.y), s.z);
    if (t <= 0.0 || seen <= 1e-6) return s;
    float diff_lum = max(max(diff_sc.x, diff_sc.y), max(diff_sc.z, 0.0));
    float cap = max(diff_lum, 0.02 / max(exposure, 1e-4)) * lerp(2.6, 0.85, t);
    return seen > cap ? s * lerp(1.0, cap / seen, t) : s;
}

// Non-RT sheen IBL limiter for cloth, hair and skin fuzz: applies the indoor mirror cap and bounds sheen by local diffuse light
// so missed sky rays never turn shaded characters or fabrics shiny/greasy.
float3 potato_no_ray_sheen(bool indoors, float3 sheen_sc, float3 diff_sc, float exposure)
{
    float3 s = potato_indoor_mirror(indoors, sheen_sc, exposure);
    float seen = max(max(s.x, s.y), s.z);
    float diff_lum = max(max(diff_sc.x, diff_sc.y), max(diff_sc.z, 0.0));
    float cap = max(diff_lum, 0.015 / max(exposure, 1e-4)) * 1.15;
    return seen > cap && seen > 1e-6 ? s * (cap / seen) : s;
}
#endif
