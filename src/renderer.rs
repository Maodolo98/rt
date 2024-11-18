use crate::scene::Scene;
use crate::camera::Camera;
use crate::ray::Ray;
use std::fs::File;
use std::io::Write;

pub struct Renderer {
    pub width: usize,  // Largeur de l'image
    pub height: usize, // Hauteur de l'image
}

impl Renderer {
    /// Crée un nouveau renderer
    pub fn new(width: usize, height: usize) -> Self {
        Renderer { width, height }
    }

    /// Rendu de la scène et sauvegarde dans un fichier PPM
    pub fn render(&self, scene: &Scene, camera: &Camera, output_file: &str) {
        let mut pixels = vec![(0, 0, 0); self.width * self.height]; // Initialisation de l'image avec des pixels noirs

        // Génération des rayons pour chaque pixel
        for y in 0..self.height {
            for x in 0..self.width {
                let ray = camera.generate_ray(x, y, self.width, self.height);
                pixels[y * self.width + x] = self.trace_ray(&ray, scene);
            }
        }

        // Sauvegarde des pixels dans un fichier PPM
        self.save_as_ppm(&pixels, output_file);
    }

    /// Trace un rayon dans la scène pour déterminer la couleur du pixel
    fn trace_ray(&self, ray: &Ray, scene: &Scene) -> (u8, u8, u8) {
        let mut closest_t = f64::INFINITY;
        let mut closest_color = (0, 0, 0);

        for object in &scene.objects {
            if let Some(t) = object.intersect(ray) {
                if t < closest_t {
                    closest_t = t;
                    closest_color = object.color();
                }
            }
        }

        closest_color // Retourne la couleur de l'objet le plus proche intersecté
    }

    /// Sauvegarde les pixels en format PPM
    fn save_as_ppm(&self, pixels: &[(u8, u8, u8)], file_name: &str) {
        let mut file = File::create(file_name).expect("Impossible de créer le fichier");

        // Écriture de l'en-tête PPM
        writeln!(file, "P3").unwrap();
        writeln!(file, "{} {}", self.width, self.height).unwrap();
        writeln!(file, "255").unwrap();

        // Écriture des données des pixels
        for &(r, g, b) in pixels {
            writeln!(file, "{} {} {}", r, g, b).unwrap();
        }
    }
}
