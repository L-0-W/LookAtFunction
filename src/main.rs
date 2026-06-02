use std::ops::{Neg, Sub};

#[derive(Debug, Clone, Copy)]
enum Method {
    CameraToWorld,
    WorldToCamera,
}

#[derive(Debug, Clone, Copy)]
struct Vec3 {
    x: f32,
    y: f32,
    z: f32,
}

#[derive(Debug, Clone, Copy)]
struct Vec4 {
    x: f32,
    y: f32,
    z: f32,
    w: f32,
}

#[derive(Debug, Clone, Copy)]
struct Matrix4x4 {
    row1: Vec4,
    row2: Vec4,
    row3: Vec4,
    row4: Vec4,
}

impl IntoIterator for Matrix4x4 {
    type Item = Vec4;
    type IntoIter = std::array::IntoIter<Self::Item, 4>;

    fn into_iter(self) -> Self::IntoIter {
        [self.row1, self.row2, self.row3, self.row4].into_iter()
    }
}

enum Matrix {
    Matrix4(Matrix4x4),
    Erro,
}

impl Matrix4x4 {
    fn new() -> Self {
        Self {
            row1: Vec4::new(0.0, 0.0, 0.0, 0.0),
            row2: Vec4::new(0.0, 0.0, 0.0, 0.0),
            row3: Vec4::new(0.0, 0.0, 0.0, 0.0),
            row4: Vec4::new(0.0, 0.0, 0.0, 0.0),
        }
    }

    // Modificado para aceitar o componente W da translação (row4)
    fn build(row1: Vec3, row2: Vec3, row3: Vec3, row4: Vec3) -> Self {
        Self {
            row1: Vec4 {
                x: row1.x,
                y: row1.y,
                z: row1.z,
                w: 0.0,
            },
            row2: Vec4 {
                x: row2.x,
                y: row2.y,
                z: row2.z,
                w: 0.0,
            },
            row3: Vec4 {
                x: row3.x,
                y: row3.y,
                z: row3.z,
                w: 0.0,
            },
            // CORREÇÃO: O último elemento da diagonal principal de uma matriz identidade/transformação deve ser 1.0
            row4: Vec4 {
                x: row4.x,
                y: row4.y,
                z: row4.z,
                w: 1.0,
            },
        }
    }
}

impl Vec3 {
    fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn dot(self, other: &Vec3) -> f32 {
        (self.x * other.x) + (self.y * other.y) + (self.z * other.z)
    }
}

impl Vec4 {
    fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }

    pub fn dot(self, other: &Vec4) -> f32 {
        (self.x * other.x) + (self.y * other.y) + (self.z * other.z) + (self.w * other.w)
    }
}

impl Neg for Vec4 {
    type Output = Vec4;
    fn neg(self) -> Self::Output {
        Vec4::new(-self.x, -self.y, -self.z, -self.w)
    }
}

impl Neg for Vec3 {
    type Output = Vec3;
    fn neg(self) -> Self::Output {
        Self::new(-self.x, -self.y, -self.z)
    }
}

impl Sub for Vec4 {
    type Output = Vec4;
    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(
            self.x - rhs.x,
            self.y - rhs.y,
            self.z - rhs.z,
            self.w - rhs.w,
        )
    }
}

impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

fn transpose(mat: Matrix4x4) -> Matrix4x4 {
    Matrix4x4 {
        row1: Vec4 {
            x: mat.row1.x,
            y: mat.row2.x,
            z: mat.row3.x,
            w: mat.row4.x,
        },
        row2: Vec4 {
            x: mat.row1.y,
            y: mat.row2.y,
            z: mat.row3.y,
            w: mat.row4.y,
        },
        row3: Vec4 {
            x: mat.row1.z,
            y: mat.row2.z,
            z: mat.row3.z,
            w: mat.row4.z,
        },
        row4: Vec4 {
            x: mat.row1.w,
            y: mat.row2.w,
            z: mat.row3.w,
            w: mat.row4.w,
        },
    }
}

fn normalize(v: Vec3) -> Vec3 {
    let len: f32 = (v.x * v.x + v.y * v.y + v.z * v.z).sqrt();
    if len == 0.0 {
        return v;
    }
    Vec3::new(v.x / len, v.y / len, v.z / len)
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

// CORREÇÃO: Aplica a translação multiplicando os eixos pelo vetor de posição da câmera (eye)
// e guardando o resultado na quarta coluna (.w) de cada linha correspondente.
fn mat4_translate_view(m: &mut Matrix4x4, eye: Vec3) {
    let r = Vec3::new(m.row1.x, m.row1.y, m.row1.z);
    let u = Vec3::new(m.row2.x, m.row2.y, m.row2.z);
    let f = Vec3::new(m.row3.x, m.row3.y, m.row3.z);

    m.row1.w = -r.dot(&eye);
    m.row2.w = -u.dot(&eye);
    m.row3.w = -f.dot(&eye);
}

fn look_at_camera_world(tmp: Vec3, from: Vec3, to: Vec3) -> Matrix {
    let forward = normalize(from - to);
    let right = normalize(cross(tmp, forward));
    let up = cross(forward, right);

    // Camera-To-World guarda a posição física 'from' diretamente na última linha (Row-Major)
    let matrix4 = Matrix4x4::build(right, up, forward, from);
    Matrix::Matrix4(matrix4)
}

fn look_at_world_camera(tmp: Vec3, eye: Vec3, center: Vec3) -> Matrix {
    let forward = normalize(eye - center); // Padrão OpenGL: Câmera aponta para -Z
    let right = normalize(cross(tmp, forward));
    let up = cross(forward, right);

    let mut matrix4 = Matrix4x4::build(right, up, forward, Vec3::new(0.0, 0.0, 0.0));

    // Aplica a translação correta na coluna .w da matriz de View
    mat4_translate_view(&mut matrix4, eye);

    Matrix::Matrix4(matrix4)
}

fn look_at(method: Method, tmp: Vec3, from: Vec3, to: Vec3) -> Matrix4x4 {
    let matrix4 = match method {
        Method::CameraToWorld => look_at_camera_world(tmp, from, to),
        Method::WorldToCamera => look_at_world_camera(tmp, from, to),
    };

    match matrix4 {
        Matrix::Erro => Matrix4x4::new(),
        Matrix::Matrix4(mt) => mt,
    }
}

fn main() {
    let tmp = Vec3::new(0.0, 1.0, 0.0);
    let from = Vec3::new(1.0, 1.0, 1.0);
    let to = Vec3::new(0.0, 0.0, 0.0);

    let matrix4_to_camera = look_at(Method::WorldToCamera, tmp, from, to);
    let matrix4_to_world = look_at(Method::CameraToWorld, tmp, from, to);

    println!("World-To-Camera (View Matrix):\n{:#?}", matrix4_to_camera);
    println!("-----------------------------------------------");
    println!(
        "Camera-To-World (Model Matrix de Câmera):\n{:#?}",
        transpose(matrix4_to_world)
    );
}
