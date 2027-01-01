//! A filled polygon that need not be convex: the painter's own polygon must be, so this one is cut into triangles ([`crate::edit::geom::fill_of`]).

use egui::{Color32, Mesh, Pos2, Shape};

use crate::edit::geom::{self, P};

/// The polygon with these corners, in order, painted in `colour`. Its edge is not smoothed: a stroke of the same ink over it smooths it.
pub(crate) fn filled_polygon(corners: &[Pos2], colour: Color32) -> Shape {
    let flat: Vec<P> = corners.iter().map(|p| (f64::from(p.x), f64::from(p.y))).collect();
    let mut work = usize::MAX;
    let (points, triangles) = geom::fill_of(&flat, &mut work);
    let mut mesh = Mesh::default();
    for p in &points {
        mesh.colored_vertex(Pos2::new(p.0 as f32, p.1 as f32), colour);
    }
    for triangle in triangles {
        let [a, b, c] = triangle.map(|i| u32::try_from(i).unwrap_or(0));
        mesh.add_triangle(a, b, c);
    }
    Shape::mesh(mesh)
}
