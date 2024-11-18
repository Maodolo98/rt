// Gestion des objets (interface commune)
pub mod sphere;
pub mod plane;
pub mod cube;
pub mod cylinder;

pub trait Object {
    fn intersect(&self, ray: &crate::ray::Ray) -> Option<f64>; // Retourne la distance si intersection
    fn color(&self) -> (u8, u8, u8); // Retourne la couleur de l'objet
}
