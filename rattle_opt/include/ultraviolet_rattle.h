/* SPDX-License-Identifier: MIT */
#ifndef ULTRAVIOLET_RATTLE_H
#define ULTRAVIOLET_RATTLE_H

#ifdef __cplusplus
extern "C" {
#endif

/*
 * All matrix buffers use column-major layout (m[col * 4 + row]).
 * Scalar buffers have length 16.
 * SoA f32x8 buffers have length 128 (16 elements * 8 lanes).
 * SoA f64x4 buffers have length 64 (16 elements * 4 lanes).
 * Callers must pass non-null, non-overlapping buffers of the required length.
 */
void uv_rattle_mat4_adjugate_base_f32(const float *m, float *out);
void uv_rattle_mat4_inversed_base_f32(const float *m, float *out);
void uv_rattle_mat4_adjugate_opt_f32(const float *m, float *out);
void uv_rattle_mat4_inversed_opt_f32(const float *m, float *out);

void uv_rattle_dmat4_adjugate_base_f64(const double *m, double *out);
void uv_rattle_dmat4_inversed_base_f64(const double *m, double *out);
void uv_rattle_dmat4_adjugate_opt_f64(const double *m, double *out);
void uv_rattle_dmat4_inversed_opt_f64(const double *m, double *out);

void uv_rattle_mat4x8_adjugate_base_f32(const float *m, float *out);
void uv_rattle_mat4x8_inversed_opt_f32(const float *m, float *out);

void uv_rattle_dmat4x4_adjugate_base_f64(const double *m, double *out);
void uv_rattle_dmat4x4_inversed_opt_f64(const double *m, double *out);

#ifdef __cplusplus
}
#endif

#endif /* ULTRAVIOLET_RATTLE_H */
