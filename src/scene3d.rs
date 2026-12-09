//! Explicit metre-space geometry shared by the viewer, scene export and print board.
use crate::{Project, review};
use serde::Serialize;
use std::fmt::Write;

pub const FLOOR_HEIGHT_M: f64 = 3.1;

#[derive(Serialize)]
pub struct Scene3d {
    schema: &'static str,
    units: &'static str,
    pub variant_id: String,
    pub objects: Vec<Mesh>,
}

#[derive(Serialize)]
pub struct Mesh {
    pub id: String,
    pub vertices: Vec<[f64; 3]>,
    pub faces: Vec<Vec<usize>>,
}

pub struct Face2d {
    pub points: Vec<[f64; 2]>,
    pub role: usize,
    depth: f64,
}

pub fn model(project: &Project, active: usize, accepted: bool) -> Result<Scene3d, &'static str> {
    let checked = review(project, active)?;
    if accepted && !checked.assessments[active].valid {
        return Err("This draft cannot be exported as an accepted 3D scene or print sheet.");
    }
    let mut objects = vec![Mesh {
        id: "site-ground".into(),
        vertices: vec![
            [0.0, 0.0, -0.05],
            [project.site.width_m, 0.0, -0.05],
            [project.site.width_m, project.site.depth_m, -0.05],
            [0.0, project.site.depth_m, -0.05],
        ],
        faces: vec![vec![0, 1, 2, 3]],
    }];
    let variant = &project.variants[active];
    for b in &variant.blocks {
        let (x, y, r, btm, z) = (
            b.x_m,
            b.y_m,
            b.x_m + b.width_m,
            b.y_m + b.depth_m,
            f64::from(b.floors) * FLOOR_HEIGHT_M,
        );
        objects.push(Mesh {
            id: format!("mass-{}", b.id),
            vertices: vec![
                [x, y, 0.0],
                [r, y, 0.0],
                [r, btm, 0.0],
                [x, btm, 0.0],
                [x, y, z],
                [r, y, z],
                [r, btm, z],
                [x, btm, z],
            ],
            faces: vec![
                vec![4, 5, 6, 7],
                vec![0, 1, 5, 4],
                vec![1, 2, 6, 5],
                vec![2, 3, 7, 6],
                vec![3, 0, 4, 7],
            ],
        });
    }
    Ok(Scene3d {
        schema: "crp445.scene/1",
        units: "m",
        variant_id: format!("{:?}", variant.id),
        objects,
    })
}

pub fn project_faces(scene: &Scene3d, azimuth: f64) -> Result<Vec<Face2d>, &'static str> {
    if !azimuth.is_finite() || !(-360.0..=360.0).contains(&azimuth) {
        return Err("Camera azimuth must be finite and within one turn.");
    }
    let (a_sin, a_cos) = azimuth.to_radians().sin_cos();
    let (p_sin, p_cos) = 32.0_f64.to_radians().sin_cos();
    let camera = [p_cos * a_sin, p_cos * a_cos, p_sin];
    let mut output = Vec::new();

    for (object_index, object) in scene.objects.iter().enumerate() {
        for (face_index, indices) in object.faces.iter().enumerate() {
            let [a, b, c] = [indices[0], indices[1], indices[2]].map(|i| object.vertices[i]);
            let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            let normal = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            if normal.iter().zip(camera).map(|(n, d)| n * d).sum::<f64>() <= 0.0 {
                continue;
            }
            let mut depth = 0.0;
            let mut points = Vec::new();
            for index in indices {
                let [x, y, z] = object.vertices[*index];
                let ground = x * a_sin + y * a_cos;
                depth += ground * p_cos + z * p_sin;
                points.push([x * a_cos - y * a_sin, z * p_cos - ground * p_sin]);
            }
            // The rectangular teaching site is a matte underlay. Its average depth
            // must not obscure a mass situated far from the reference origin.
            let role = if object_index == 0 {
                0
            } else if face_index == 0 {
                1
            } else {
                2 + face_index % 2
            };
            output.push(Face2d {
                points,
                role,
                depth: if role == 0 {
                    f64::NEG_INFINITY
                } else {
                    depth / indices.len() as f64
                },
            });
        }
    }
    output.sort_by(|a, b| a.depth.total_cmp(&b.depth));
    Ok(output)
}

pub fn bounds(faces: &[Face2d]) -> [f64; 4] {
    let mut out = [
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    ];
    for [x, y] in faces.iter().flat_map(|f| &f.points) {
        out[0] = out[0].min(*x);
        out[1] = out[1].min(*y);
        out[2] = out[2].max(*x);
        out[3] = out[3].max(*y);
    }
    out
}

pub fn svg(project: &Project, active: usize, azimuth: f64) -> Result<String, &'static str> {
    let scene = model(project, active, false)?;
    let faces = project_faces(&scene, azimuth)?;
    let [left, bottom, right, top] = bounds(&faces);
    let colors = ["#dce8dd", "#91ad98", "#426858", "#557e6b"];
    let mut out = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{} {} {} {}" role="img" aria-label="Orthographic three-dimensional model">"##,
        left - 5.0,
        -top - 5.0,
        right - left + 10.0,
        top - bottom + 10.0
    );
    for face in faces {
        out.push_str("<polygon points=\"");
        for [x, y] in face.points {
            let _ = write!(out, "{x:.4},{:.4} ", -y);
        }
        let _ = write!(
            out,
            r##"" fill="{}" stroke="#29483e" stroke-width=".16"/>"##,
            colors[face.role]
        );
    }
    out.push_str("</svg>");
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn geometry_has_height_and_reprojects_after_rotation() {
        let project = Project::default();
        let scene = model(&project, 0, true).expect("scene");
        assert_eq!(scene.objects[1].vertices[6][2], 12.4);
        assert_ne!(svg(&project, 0, 30.0), svg(&project, 0, 75.0));
        assert!(svg(&project, 0, f64::INFINITY).is_err());
    }
    #[test]
    fn rejected_geometry_is_visitable_but_not_an_accepted_scene() {
        let mut project = Project::default();
        project.variants[0].blocks[0].x_m = 38.1;
        assert!(svg(&project, 0, 40.0).is_ok());
        assert!(model(&project, 0, true).is_err());
    }
}
