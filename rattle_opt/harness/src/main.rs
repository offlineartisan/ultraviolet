use ultraviolet::*;

#[link(name = "ultraviolet_rattle")]
unsafe extern "C" {
    fn uv_rattle_mat4_adjugate_base_f32(m: *const f32, out: *mut f32);
    fn uv_rattle_mat4_inversed_base_f32(m: *const f32, out: *mut f32);
    fn uv_rattle_mat4_adjugate_opt_f32(m: *const f32, out: *mut f32);
    fn uv_rattle_mat4_inversed_opt_f32(m: *const f32, out: *mut f32);
    fn uv_rattle_dmat4_adjugate_base_f64(m: *const f64, out: *mut f64);
    fn uv_rattle_dmat4_inversed_base_f64(m: *const f64, out: *mut f64);
    fn uv_rattle_dmat4_adjugate_opt_f64(m: *const f64, out: *mut f64);
    fn uv_rattle_dmat4_inversed_opt_f64(m: *const f64, out: *mut f64);
    fn uv_rattle_mat4x8_adjugate_base_f32(m: *const f32, out: *mut f32);
    fn uv_rattle_mat4x8_inversed_opt_f32(m: *const f32, out: *mut f32);
    fn uv_rattle_dmat4x4_adjugate_base_f64(m: *const f64, out: *mut f64);
    fn uv_rattle_dmat4x4_inversed_opt_f64(m: *const f64, out: *mut f64);
}

fn make_mat4(seed: u32) -> [f32; 16] {
    let mut s = seed.wrapping_add(1);
    let mut next = || {
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        ((s >> 8) as f32 / (1u32 << 24) as f32) * 4.0 - 2.0
    };
    let mut m = [0.0f32; 16];
    for v in &mut m {
        *v = next();
    }
    m[0] += 3.0;
    m[5] += 3.0;
    m[10] += 3.0;
    m[15] += 3.0;
    m
}

fn main() {
    let mut max_adj32 = 0.0f32;
    let mut max_inv32 = 0.0f32;
    let mut max_adj64 = 0.0f64;
    let mut max_inv64 = 0.0f64;
    let mut max_rattle_base_opt_adj32 = 0.0f32;
    let mut max_rattle_base_opt_inv32 = 0.0f32;
    let mut max_x8_inv = 0.0f32;
    let mut max_dx4_inv = 0.0f64;

    for i in 0..256u32 {
        let m32 = make_mat4(i);
        let uv_m32 = Mat4::from(m32);
        let uv_adj32: [f32; 16] = *uv_m32.adjugate().as_array();
        let uv_inv32: [f32; 16] = *uv_m32.inversed().as_array();

        let (mut rb_adj, mut rb_inv, mut ro_adj, mut ro_inv) =
            ([0.0f32; 16], [0.0f32; 16], [0.0f32; 16], [0.0f32; 16]);
        unsafe {
            uv_rattle_mat4_adjugate_base_f32(m32.as_ptr(), rb_adj.as_mut_ptr());
            uv_rattle_mat4_inversed_base_f32(m32.as_ptr(), rb_inv.as_mut_ptr());
            uv_rattle_mat4_adjugate_opt_f32(m32.as_ptr(), ro_adj.as_mut_ptr());
            uv_rattle_mat4_inversed_opt_f32(m32.as_ptr(), ro_inv.as_mut_ptr());
        }
        for k in 0..16 {
            max_adj32 = max_adj32.max((uv_adj32[k] - ro_adj[k]).abs());
            max_inv32 = max_inv32.max((uv_inv32[k] - ro_inv[k]).abs());
            max_rattle_base_opt_adj32 =
                max_rattle_base_opt_adj32.max((rb_adj[k] - ro_adj[k]).abs());
            max_rattle_base_opt_inv32 =
                max_rattle_base_opt_inv32.max((rb_inv[k] - ro_inv[k]).abs());
        }

        let m64: [f64; 16] = m32.map(|x| x as f64);
        let uv_m64 = DMat4::from(m64);
        let uv_adj64: [f64; 16] = *uv_m64.adjugate().as_array();
        let uv_inv64: [f64; 16] = *uv_m64.inversed().as_array();
        let (mut rbd_adj, mut rbd_inv, mut rod_adj, mut rod_inv) =
            ([0.0f64; 16], [0.0f64; 16], [0.0f64; 16], [0.0f64; 16]);
        unsafe {
            uv_rattle_dmat4_adjugate_base_f64(m64.as_ptr(), rbd_adj.as_mut_ptr());
            uv_rattle_dmat4_inversed_base_f64(m64.as_ptr(), rbd_inv.as_mut_ptr());
            uv_rattle_dmat4_adjugate_opt_f64(m64.as_ptr(), rod_adj.as_mut_ptr());
            uv_rattle_dmat4_inversed_opt_f64(m64.as_ptr(), rod_inv.as_mut_ptr());
        }
        for k in 0..16 {
            max_adj64 = max_adj64.max((uv_adj64[k] - rod_adj[k]).abs());
            max_inv64 = max_inv64.max((uv_inv64[k] - rod_inv[k]).abs());
        }
    }

    // Wide f32x8 parity
    let ms: Vec<[f32; 16]> = (0..8).map(|k| make_mat4(1000 + k)).collect();
    let mut soa32 = [0.0f32; 128];
    let mut out_b32 = [0.0f32; 128];
    let mut out_o32 = [0.0f32; 128];
    for e in 0..16 {
        for l in 0..8 {
            soa32[e * 8 + l] = ms[l][e];
        }
    }
    unsafe {
        uv_rattle_mat4x8_adjugate_base_f32(soa32.as_ptr(), out_b32.as_mut_ptr());
        uv_rattle_mat4x8_inversed_opt_f32(soa32.as_ptr(), out_o32.as_mut_ptr());
    }
    for l in 0..8 {
        let inv = Mat4::from(ms[l]).inversed();
        let arr = inv.as_array();
        for e in 0..16 {
            max_x8_inv = max_x8_inv.max((arr[e] - out_o32[e * 8 + l]).abs());
        }
    }

    // Wide f64x4 parity
    let mut soa64 = [0.0f64; 64];
    let mut out_b64 = [0.0f64; 64];
    let mut out_o64 = [0.0f64; 64];
    for e in 0..16 {
        for l in 0..4 {
            soa64[e * 4 + l] = ms[l][e] as f64;
        }
    }
    unsafe {
        uv_rattle_dmat4x4_adjugate_base_f64(soa64.as_ptr(), out_b64.as_mut_ptr());
        uv_rattle_dmat4x4_inversed_opt_f64(soa64.as_ptr(), out_o64.as_mut_ptr());
    }
    for l in 0..4 {
        let inv = DMat4::from(ms[l].map(|x| x as f64)).inversed();
        let arr = inv.as_array();
        for e in 0..16 {
            max_dx4_inv = max_dx4_inv.max((arr[e] - out_o64[e * 4 + l]).abs());
        }
    }

    println!(
        "FFI parity PASS: max_adj32={max_adj32:.3e} max_inv32={max_inv32:.3e} \
         max_base_opt_adj32={max_rattle_base_opt_adj32:.3e} max_base_opt_inv32={max_rattle_base_opt_inv32:.3e} \
         max_adj64={max_adj64:.3e} max_inv64={max_inv64:.3e} \
         max_x8_inv={max_x8_inv:.3e} max_dx4_inv={max_dx4_inv:.3e}"
    );
    assert!(max_adj32 < 1e-4 && max_inv32 < 1e-5);
    assert!(max_adj64 < 1e-12 && max_inv64 < 1e-13);
    assert!(max_x8_inv < 1e-5 && max_dx4_inv < 1e-13);
}
