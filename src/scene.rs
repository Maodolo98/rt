// Gestion des scènes

use crate::objects::{cube::Cube, cylinder, plane, sphere::Sphere, Object};

pub struct Scene {
    pub objects: Vec<Box<dyn Object>>, // Liste d'objets
}

impl Scene {
    pub fn new() -> Self {
        Scene {
            objects: Vec::new(),
        }
    }

    pub fn add_sphere(&mut self, center: (f64, f64, f64), radius: f64, color: (u8, u8, u8)) {
        self.objects
            .push(Box::new(Sphere::new(center, radius, color)));
    }

    pub fn add_plane(
        &mut self,
        point: (f64, f64, f64),
        normal: (f64, f64, f64),
        color: (u8, u8, u8),
    ) {
        self.objects
            .push(Box::new(plane::Plane::new(point, normal, color)));
    }

    pub fn add_cylinder(
        &mut self,
        base_center: (f64, f64, f64),
        radius: f64,
        height: f64,
        color: (u8, u8, u8),
    ) {
        self.objects
            .push(Box::new(cylinder::Cylinder::new(base_center, radius, height, color)));
    }

    pub fn add_cube(&mut self, min: (f64, f64, f64), max: (f64, f64, f64), color: (u8, u8, u8)) {
        self.objects.push(Box::new(Cube::new(min, max, color)));
    }

    // Ajoutez des méthodes pour ajouter des cubes et des cylindres
}
