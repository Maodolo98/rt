// Gestion des lumières
use crate::ray::Ray;
use crate::scene::Scene;

/// Source de lumière dans la scène
pub struct Light {
    pub position: (f64, f64, f64), // Position de la source de lumière
    pub intensity: f64,           // Intensité de la lumière
}

impl Light {
    pub fn new(position: (f64, f64, f64), intensity: f64) -> Self {
        Light { position, intensity }
    }
}

/// Calcul de l'éclairage pour un point donné
pub fn compute_lighting(
    point: (f64, f64, f64),
    normal: (f64, f64, f64),
    view: (f64, f64, f64),
    scene: &Scene,
    lights: &[Light],
    shininess: f64,
) -> f64 {
    let mut intensity = 0.0;

    for light in lights {
        // Direction vers la lumière
        let light_dir = normalize((
            light.position.0 - point.0,
            light.position.1 - point.1,
            light.position.2 - point.2,
        ));

        // Ombres : vérifier si un objet bloque la lumière
        let shadow_ray = Ray::new(point, light_dir);
        if is_in_shadow(&shadow_ray, scene, light.position) {
            continue;
        }

        // Diffuse : intensité proportionnelle au cosinus de l'angle entre la normale et la lumière
        let dot = dot_product(normal, light_dir).max(0.0);
        intensity += light.intensity * dot;

        // Spéculaire : brillance en fonction du shininess
        let reflect_dir = reflect(light_dir, normal);
        let specular = dot_product(view, reflect_dir).max(0.0).powf(shininess);
        intensity += light.intensity * specular;
    }

    intensity.clamp(0.0, 1.0) // Clamp entre 0 et 1
}

/// Vérifie si un point est dans l'ombre
fn is_in_shadow(ray: &Ray, scene: &Scene, light_position: (f64, f64, f64)) -> bool {
    for object in &scene.objects {
        if let Some(t) = object.intersect(ray) {
            let hit_point = (
                ray.origin.0 + t * ray.direction.0,
                ray.origin.1 + t * ray.direction.1,
                ray.origin.2 + t * ray.direction.2,
            );
            let dist_to_light = distance(ray.origin, light_position);
            let dist_to_hit = distance(ray.origin, hit_point);
            if dist_to_hit < dist_to_light {
                return true; // Objet bloque la lumière
            }
        }
    }
    false
}

/// Normalise un vecteur
fn normalize(vector: (f64, f64, f64)) -> (f64, f64, f64) {
    let magnitude = (vector.0 * vector.0 + vector.1 * vector.1 + vector.2 * vector.2).sqrt();
    (vector.0 / magnitude, vector.1 / magnitude, vector.2 / magnitude)
}

/// Produit scalaire de deux vecteurs
fn dot_product(v1: (f64, f64, f64), v2: (f64, f64, f64)) -> f64 {
    v1.0 * v2.0 + v1.1 * v2.1 + v1.2 * v2.2
}

/// Calcule le vecteur réfléchi
fn reflect(vector: (f64, f64, f64), normal: (f64, f64, f64)) -> (f64, f64, f64) {
    let dot = dot_product(vector, normal);
    (
        vector.0 - 2.0 * dot * normal.0,
        vector.1 - 2.0 * dot * normal.1,
        vector.2 - 2.0 * dot * normal.2,
    )
}

/// Calcule la distance entre deux points
fn distance(p1: (f64, f64, f64), p2: (f64, f64, f64)) -> f64 {
    ((p2.0 - p1.0).powi(2) + (p2.1 - p1.1).powi(2) + (p2.2 - p1.2).powi(2)).sqrt()
}
