#![feature(iter_array_chunks)]

use core::fmt;
use std::default;
use std::fmt::Write;
/// Will act as a command line filter taking PPM (or other similar formats) applying any number of filters and outputs PPM (again or other similar format)
use std::io::{self, stdout, BufRead, BufReader, Read};
use std::iter::Zip;

#[derive(Debug, Clone)]
struct Pixel {
    r: u8,
    g: u8,
    b: u8,
}

impl Pixel {
    fn default() -> Self {
        return Pixel { r: 0, g: 0, b: 0 };
    }

    fn to_grayscale(&self) -> u8 {
        return (0.299 * self.r as f32 + 0.587 * self.g as f32 + 0.114 * self.b as f32) as u8;
    }

    fn from_bit(b: u8) -> Self {
        return Pixel {
            r: (b ^ 1) * 255,
            g: (b ^ 1) * 255,
            b: (b ^ 1) * 255,
        };
    }
}

#[derive(Debug)]
enum PixelStatus {
    Supressed,
    Weak,
    Strong,
}

#[derive(Debug)]
enum Magic {
    P1,
    P2,
    P3,
    P4,
    P5,
    P6,
}

impl fmt::Display for Magic {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(Debug)]
enum Angle {
    _0,
    _45,
    _90,
    _135,
}

impl Angle {
    fn from_raw(x: f64) -> Self {
        if x >= 0. && x <= 22.5 || x >= 157.5 && x <= 180. {
            Self::_0
        } else if x > 22.5 && x <= 67.5 {
            Self::_45
        } else if x > 67.5 && x <= 112.5 {
            Self::_90
        } else if x > 112.5 && x < 157.5 {
            Self::_135
        } else {
            Self::_0
        }
    }
}

struct Dimensions {
    width: u32,
    height: u32,
}

struct PPM {
    dims: Dimensions,
    max_val: u8,
    image: Vec<Pixel>,
}

impl PPM {
    fn default() -> Self {
        PPM {
            dims: Dimensions {
                width: 0,
                height: 0,
            },
            max_val: 0,
            image: Vec::<Pixel>::default(),
        }
    }

    fn to_p1(&self) -> Result<String, Box<dyn std::error::Error>> {
        let mut s = String::new();
        write!(
            s,
            "{}\n{} {}\n",
            Magic::P1.to_string(),
            self.dims.width,
            self.dims.height
        )?;

        let st: String = self
            .image
            .chunks(self.dims.width as usize)
            .map(|chunk| {
                chunk
                    .iter()
                    .map(|p| {
                        if p.to_grayscale() >= self.max_val / 2 {
                            '1'
                        } else {
                            '0'
                        }
                    })
                    .collect()
            })
            .collect::<Vec<String>>()
            .join("\n");
        write!(s, "{}", st)?;

        return Ok(s);
    }

    fn to_p2(&self) -> Result<String, Box<dyn std::error::Error>> {
        let mut s = String::new();
        write!(
            s,
            "{}\n{} {}\n{}\n",
            Magic::P2.to_string(),
            self.dims.width,
            self.dims.height,
            self.max_val,
        )?;

        let st: String = self
            .image
            .chunks(self.dims.width as usize)
            .map(|chunk| {
                chunk
                    .iter()
                    .map(|p| format!("{:3}", p.to_grayscale()))
                    .collect::<Vec<String>>()
                    .join(" ")
            })
            .collect::<Vec<String>>()
            .join("\n");
        write!(s, "{}", st)?;

        return Ok(s);
    }

    fn to_p3(&self) -> Result<String, Box<dyn std::error::Error>> {
        let mut s = String::new();
        write!(
            s,
            "{}\n{} {}\n{}\n",
            Magic::P3.to_string(),
            self.dims.width,
            self.dims.height,
            self.max_val,
        )?;

        let st: String = self
            .image
            .chunks(self.dims.width as usize)
            .map(|chunk| {
                chunk
                    .iter()
                    .map(|p| format!("{:3} {:3} {:3}", p.r, p.g, p.b))
                    .collect::<Vec<String>>()
                    .join("    ")
            })
            .collect::<Vec<String>>()
            .join("\n");
        write!(s, "{}", st)?;

        return Ok(s);
    }

    fn to_p4(&self) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let mut buf = Vec::<u8>::new();

        let str_bytes = format!(
            "{}\n{} {}\n",
            Magic::P4.to_string(),
            self.dims.width,
            self.dims.height
        );
        buf.extend(str_bytes.into_bytes());

        let img_bytes: Vec<_> = self
            .image
            .iter()
            .map(|p| {
                if p.to_grayscale() >= self.max_val / 2 {
                    0
                } else {
                    1
                }
            })
            .collect::<Vec<_>>()
            .chunks(self.dims.width as usize)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|row| {
                row.chunks(8)
                    .map(|bytes| {
                        (bytes.get(0).unwrap_or(&0u8) << 7)
                            | (bytes.get(1).unwrap_or(&0u8) << 6)
                            | (bytes.get(2).unwrap_or(&0u8) << 5)
                            | (bytes.get(3).unwrap_or(&0u8) << 4)
                            | (bytes.get(4).unwrap_or(&0u8) << 3)
                            | (bytes.get(5).unwrap_or(&0u8) << 2)
                            | (bytes.get(6).unwrap_or(&0u8) << 1)
                            | (bytes.get(7).unwrap_or(&0u8) << 0)
                    })
                    .collect::<Vec<_>>()
            })
            .flatten()
            .collect();

        buf.extend(img_bytes);

        return Ok(buf);
    }

    fn to_p5(&self) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let mut buf = Vec::<u8>::new();

        let str_bytes = format!(
            "{}\n{} {}\n{}\n",
            Magic::P5.to_string(),
            self.dims.width,
            self.dims.height,
            self.max_val
        );
        buf.extend(str_bytes.into_bytes());

        let img_bytes: Vec<_> = self.image.iter().map(|p| p.to_grayscale()).collect();

        buf.extend(img_bytes);

        return Ok(buf);
    }

    fn to_p6(&self) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let mut buf = Vec::<u8>::new();

        let str_bytes = format!(
            "{}\n{} {}\n{}\n",
            Magic::P6.to_string(),
            self.dims.width,
            self.dims.height,
            self.max_val
        );
        buf.extend(str_bytes.into_bytes());

        let img_bytes: Vec<_> = self
            .image
            .iter()
            .map(|p| [p.r, p.g, p.b])
            .flatten()
            .collect();

        buf.extend(img_bytes);

        return Ok(buf);
    }

    fn horizontal_flip(&mut self) -> PPM {
        let mut out = PPM {
            dims: Dimensions {
                width: self.dims.width,
                height: self.dims.height,
            },
            max_val: self.max_val,
            image: self.image.clone(),
        };

        for row in 0..out.dims.height {
            for col in 0..out.dims.width / 2 {
                out.image.swap(
                    (row * out.dims.width + col) as usize,
                    (row * out.dims.width + out.dims.width - col - 1) as usize,
                );
            }
        }

        return out;
    }

    fn vertical_flip(&mut self) -> PPM {
        let mut out = PPM {
            dims: Dimensions {
                width: self.dims.width,
                height: self.dims.height,
            },
            max_val: self.max_val,
            image: self.image.clone(),
        };

        for row in 0..out.dims.height / 2 {
            for col in 0..out.dims.width {
                out.image.swap(
                    (row * out.dims.width + col) as usize,
                    ((out.dims.height - row - 1) * out.dims.width + col) as usize,
                );
            }
        }

        return out;
    }

    fn set_quantize(&self, new_quantize: u8) -> PPM {
        let factor = (new_quantize as f64) / (self.max_val as f64);

        return PPM {
            dims: Dimensions {
                width: self.dims.width,
                height: self.dims.height,
            },
            max_val: new_quantize,
            image: self
                .image
                .iter()
                .map(|x| Pixel {
                    r: (x.r as f64 * factor) as u8,
                    g: (x.g as f64 * factor) as u8,
                    b: (x.b as f64 * factor) as u8,
                })
                .collect(),
        };
    }

    fn gaussian_blur(&self, sigma: f64) -> Self {
        let mut i = PPM::default();
        i.dims.width = self.dims.width;
        i.dims.height = self.dims.height;
        i.max_val = self.max_val;
        i.image
            .resize((i.dims.width * i.dims.height) as usize, Pixel::default());

        let steps = (6. * sigma).ceil() as i32;
        let mut g_table: Vec<_> = (-steps..=steps)
            .into_iter()
            .map(|x| {
                (
                    x,
                    (1. / (2. * std::f64::consts::PI * sigma.powi(2)))
                        * (-(x as f64 * x as f64) / (2. * sigma.powi(2))).exp(),
                )
            })
            .collect();
        let g_sum: f64 = g_table.iter().copied().map(|x| x.1).sum();
        g_table.iter_mut().for_each(|x| x.1 /= g_sum);

        // Horizontal pass
        for row in 0..self.dims.height {
            for col in 0..self.dims.width {
                let mut avg_sum = (0., 0., 0.);

                for g in &g_table {
                    if col as i32 + g.0 < 0 || col as i32 + g.0 >= self.dims.width as i32 {
                        continue;
                    }

                    let idx = (row * self.dims.width) as usize + (col as i64 + g.0 as i64) as usize;

                    avg_sum.0 += self.image[idx].r as f64 * g.1;
                    avg_sum.1 += self.image[idx].g as f64 * g.1;
                    avg_sum.2 += self.image[idx].b as f64 * g.1;
                }

                i.image[(row * self.dims.width + col) as usize].r = (avg_sum.0) as u8;
                i.image[(row * self.dims.width + col) as usize].g = (avg_sum.1) as u8;
                i.image[(row * self.dims.width + col) as usize].b = (avg_sum.2) as u8;
            }
        }

        // Vertical pass
        for row in 0..self.dims.height {
            for col in 0..self.dims.width {
                let mut avg_sum = (0., 0., 0.);

                for g in &g_table {
                    if row as i32 + g.0 < 0 || row as i32 + g.0 >= self.dims.height as i32 {
                        continue;
                    }

                    let idx = ((row as i64 + g.0 as i64) * self.dims.width as i64) as usize
                        + (col) as usize;

                    avg_sum.0 += i.image[idx].r as f64 * g.1;
                    avg_sum.1 += i.image[idx].g as f64 * g.1;
                    avg_sum.2 += i.image[idx].b as f64 * g.1;
                }

                i.image[(row * self.dims.width + col) as usize].r = (avg_sum.0) as u8;
                i.image[(row * self.dims.width + col) as usize].g = (avg_sum.1) as u8;
                i.image[(row * self.dims.width + col) as usize].b = (avg_sum.2) as u8;
            }
        }

        return i;
    }

    fn sobel_operator(&self) -> (Vec<u8>, Vec<Angle>) {
        let mut g: Vec<(i16, i16)> = Vec::new();

        let x_kernel = [
            (-1, -1, -1i16),
            (-1, 1, 1),
            (0, -1, -2),
            (0, 1, 2),
            (1, -1, -1),
            (1, 1, 1),
        ];

        let y_kernel = [
            (-1, -1, -1i16),
            (-1, 0, -2),
            (-1, 1, -1),
            (1, -1, 1),
            (1, 0, 2),
            (1, 1, 1),
        ];

        for row in 0..self.dims.height {
            for col in 0..self.dims.width {
                let mut x_sum = 0;
                for (row_offset, col_offset, val) in x_kernel {
                    if row as i64 + row_offset < 0
                        || row as i64 + row_offset >= self.dims.height as i64
                        || col as i64 + col_offset < 0
                        || col as i64 + col_offset >= self.dims.width as i64
                    {
                        continue;
                    }
                    x_sum += self.image[((row as i64 + row_offset) * self.dims.width as i64)
                        as usize
                        + (col as i64 + col_offset) as usize]
                        .to_grayscale() as i16
                        * val;
                }

                let mut y_sum = 0;
                for (row_offset, col_offset, val) in y_kernel {
                    if row as i64 + row_offset < 0
                        || row as i64 + row_offset >= self.dims.height as i64
                        || col as i64 + col_offset < 0
                        || col as i64 + col_offset >= self.dims.width as i64
                    {
                        continue;
                    }
                    y_sum += self.image[((row as i64 + row_offset) * self.dims.width as i64)
                        as usize
                        + (col as i64 + col_offset) as usize]
                        .to_grayscale() as i16
                        * val;
                }
                g.push((x_sum, y_sum));
            }
        }

        g.iter()
            .map(|x| {
                (
                    ((x.0 as i32 * x.0 as i32) + (x.1 as i32 * x.1 as i32)).isqrt() as u8,
                    Angle::from_raw((x.1 as f64).atan2(x.0 as f64).to_degrees().abs()),
                )
            })
            .collect()
    }

    fn gradient_magnitude_thresholding(&self, grad_dir: (&Vec<u8>, &Vec<Angle>)) -> Vec<u8> {
        let mut updated_gradients: Vec<u8> = Vec::new();
        updated_gradients.resize(self.dims.height as usize * self.dims.width as usize, 0);

        for row in 0..self.dims.height {
            for col in 0..self.dims.width {
                let idx = (row * self.dims.width + col) as usize;

                if grad_dir.0[idx] == 0 {
                    continue;
                }

                let (r1, c1, r2, c2) = match grad_dir.1[idx] {
                    Angle::_0 => (0, -1, 0, 1),
                    Angle::_45 => (-1, 1, 1, -1),
                    Angle::_90 => (-1, 0, 1, 0),
                    Angle::_135 => (-1, -1, 1, 1),
                };

                let neighbor_max = std::cmp::max(
                    *optional_index(row as i32 + r1, col as i32 + c1, &self.dims)
                        .and_then(|idx| grad_dir.0.get(idx))
                        .unwrap_or(&0u8),
                    *optional_index(row as i32 + r2, col as i32 + c2, &self.dims)
                        .and_then(|idx| grad_dir.0.get(idx))
                        .unwrap_or(&0u8),
                );

                if grad_dir.0[idx] > neighbor_max {
                    updated_gradients[idx] = grad_dir.0[idx];
                }
            }
        }

        return updated_gradients;
    }

    fn double_threshold(&self, updated_gradients: &Vec<u8>) -> Vec<PixelStatus> {
        updated_gradients
            .iter()
            .map(|x| {
                if *x < 16 {
                    PixelStatus::Supressed
                } else if *x < 76 {
                    PixelStatus::Weak
                } else {
                    PixelStatus::Strong
                }
            })
            .collect()
    }

    fn hysteresis(&self, p: &Vec<PixelStatus>) -> Vec<bool> {
        let mut v: Vec<bool> = Vec::new();
        v.resize((self.dims.width * self.dims.height) as usize, false);

        let offsets = [
            (-1, -1),
            (-1, 0),
            (-1, 1),
            (0, -1),
            (0, 1),
            (1, -1),
            (1, 0),
            (1, 1),
        ];
        for row in 0..self.dims.height {
            for col in 0..self.dims.width {
                let strong_neighbor = match p[(row * self.dims.width + col) as usize] {
                    PixelStatus::Weak => offsets
                        .iter()
                        .map(|x| {
                            let oi = optional_index(row as i32 + x.0, col as i32 + x.1, &self.dims);
                            (
                                oi.and_then(|idx| p.get(idx))
                                    .unwrap_or(&PixelStatus::Supressed),
                                oi.and_then(|idx| v.get(idx)).unwrap_or(&false),
                            )
                        })
                        .any(|x| {
                            *x.1 || match *x.0 {
                                PixelStatus::Strong => true,
                                _ => false,
                            }
                        }),
                    _ => false,
                };

                if strong_neighbor {
                    v[(row * self.dims.width + col) as usize] = true;
                } else {
                    v[(row * self.dims.width + col) as usize] =
                        match p[(row * self.dims.width + col) as usize] {
                            PixelStatus::Strong => true,
                            _ => false,
                        };
                }
            }
        }

        return v;
    }

    fn invert(&self) -> PPM {
        return PPM {
            dims: Dimensions {
                width: self.dims.width,
                height: self.dims.height,
            },
            max_val: self.max_val,
            image: self
                .image
                .iter()
                .map(|x| Pixel {
                    r: ((1.0 - (x.r as f64 / self.max_val as f64)) * self.max_val as f64) as u8,
                    g: ((1.0 - (x.g as f64 / self.max_val as f64)) * self.max_val as f64) as u8,
                    b: ((1.0 - (x.b as f64 / self.max_val as f64)) * self.max_val as f64) as u8,
                })
                .collect(),
        };
    }

    fn multiply(&self, other: &Self) -> PPM {
        return PPM {
            dims: Dimensions {
                width: self.dims.width,
                height: self.dims.height,
            },
            max_val: self.max_val,
            image: self
                .image
                .iter()
                .zip(&other.image)
                .map(|x| {
                    let (s, d) = x;
                    Pixel {
                        r: (((s.r as f64 / self.max_val as f64)
                            * (d.r as f64 / other.max_val as f64))
                            * self.max_val as f64) as u8,
                        g: (((s.g as f64 / self.max_val as f64)
                            * (d.g as f64 / other.max_val as f64))
                            * self.max_val as f64) as u8,
                        b: (((s.b as f64 / self.max_val as f64)
                            * (d.b as f64 / other.max_val as f64))
                            * self.max_val as f64) as u8,
                    }
                })
                .collect(),
        };
    }
}

fn optional_index(row: i32, col: i32, d: &Dimensions) -> Option<usize> {
    if row >= 0 && col >= 0 && row < d.height as i32 - 1 && col < d.width as i32 - 1 {
        Some((row * d.width as i32 + col) as usize)
    } else {
        None
    }
}

impl Magic {
    fn from_str(s: &str) -> Result<Self, &'static str> {
        match s {
            "P1" => Ok(Self::P1),
            "P2" => Ok(Self::P2),
            "P3" => Ok(Self::P3),
            "P4" => Ok(Self::P4),
            "P5" => Ok(Self::P5),
            "P6" => Ok(Self::P6),
            _ => Err("Invalid Magic Enum Varient"),
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let stdin = io::stdin();

    let image = read_ppm(stdin.lock())?;

    let blurred = image.gaussian_blur(2.);
    let (grad, angle) = blurred.sobel_operator();
    let thresholded = image.gradient_magnitude_thresholding((&grad, &angle));
    let dt = image.double_threshold(&thresholded);
    let final_image = image.hysteresis(&dt);
    let i = PPM {
        dims: Dimensions {
            width: image.dims.width,
            height: image.dims.height,
        },
        max_val: image.max_val,
        image: final_image
            .iter()
            .map(|x| Pixel {
                r: *x as u8 * 255,
                g: *x as u8 * 255,
                b: *x as u8 * 255,
            })
            .collect(),
    };
    let output = i.to_p1()?;
    println!("{}", output);

    Ok(())
}

fn read_ppm(mut r: impl BufRead) -> Result<PPM, Box<dyn std::error::Error>> {
    let magic_number = {
        let mut magic_str = String::new();
        r.read_line(&mut magic_str)?;

        Magic::from_str(&magic_str.trim())?
    };

    let (width, height) = {
        let mut line = String::new();
        r.read_line(&mut line)?;

        while line.starts_with('#') {
            line.clear();
            r.read_line(&mut line)?;
        }

        let parts: Vec<_> = line
            .trim()
            .split(' ')
            .map(|x| x.parse::<u32>().unwrap_or_default())
            .collect();

        (parts[0], parts[1])
    };

    let max_value = match magic_number {
        Magic::P2 | Magic::P3 | Magic::P5 | Magic::P6 => {
            let mut max_str = String::new();
            r.read_line(&mut max_str)?;

            max_str.trim().parse::<u8>()?
        }
        _ => u8::default(),
    };

    let image = match magic_number {
        Magic::P1 => {
            // ASCII Format
            let mut buf = String::new();
            r.read_to_string(&mut buf)?;

            let image: Vec<_> = buf
                .chars()
                .filter(|c| !c.is_whitespace())
                .map(|c| c == '1')
                .collect();

            PPM {
                dims: Dimensions {
                    width: width,
                    height: height,
                },
                max_val: 255,
                image: image
                    .iter()
                    .map(|b| Pixel {
                        r: !*b as u8 * 255,
                        g: !*b as u8 * 255,
                        b: !*b as u8 * 255,
                    })
                    .collect(),
            }
        }
        Magic::P2 => {
            // ASCII Format
            let mut buf = String::new();
            r.read_to_string(&mut buf)?;

            let image: Vec<_> = buf
                .split_whitespace()
                .map(|g| g.parse::<u8>().unwrap_or_default())
                .collect();

            PPM {
                dims: Dimensions {
                    width: width,
                    height: height,
                },
                max_val: max_value,
                image: image
                    .iter()
                    .map(|g| Pixel {
                        r: *g,
                        g: *g,
                        b: *g,
                    })
                    .collect(),
            }
        }
        Magic::P3 => {
            // ASCII Format
            let mut buf = String::new();
            r.read_to_string(&mut buf)?;

            let image: Vec<_> = buf
                .split_whitespace()
                .map(|g| g.parse::<u8>().unwrap_or_default())
                .collect();

            PPM {
                dims: Dimensions {
                    width: width,
                    height: height,
                },
                max_val: max_value,
                image: image
                    .chunks(3)
                    .map(|chunk| Pixel {
                        r: *(chunk.get(0).unwrap_or(&0u8)),
                        g: *(chunk.get(1).unwrap_or(&0u8)),
                        b: *(chunk.get(2).unwrap_or(&0u8)),
                    })
                    .collect(),
            }
        }
        Magic::P4 => {
            // Raw Format
            let b: Vec<_> = r.bytes().into_iter().collect();

            let image: Vec<_> = b
                .chunks(width.div_ceil(8) as usize)
                .map(|chunk| {
                    chunk
                        .iter()
                        .map(|byte| byte.as_ref().unwrap_or(&0u8))
                        .map(|byte| {
                            [
                                Pixel::from_bit(byte >> 7 & 1),
                                Pixel::from_bit(byte >> 6 & 1),
                                Pixel::from_bit(byte >> 5 & 1),
                                Pixel::from_bit(byte >> 4 & 1),
                                Pixel::from_bit(byte >> 3 & 1),
                                Pixel::from_bit(byte >> 2 & 1),
                                Pixel::from_bit(byte >> 1 & 1),
                                Pixel::from_bit(byte >> 0 & 1),
                            ]
                        })
                        .flatten()
                        .take(width as usize)
                })
                .flatten()
                .collect();

            PPM {
                dims: Dimensions {
                    width: width,
                    height: height,
                },
                max_val: 255,
                image: image,
            }
        }
        Magic::P5 => {
            // Raw Format
            let image: Vec<_> = r
                .bytes()
                .map(|b| b.unwrap_or(0u8))
                .map(|b| Pixel { r: b, g: b, b: b })
                .collect();

            PPM {
                dims: Dimensions {
                    width: width,
                    height: height,
                },
                max_val: max_value,
                image: image,
            }
        }
        Magic::P6 => {
            // Raw Format
            let image: Vec<_> = r
                .bytes()
                .array_chunks::<3>()
                .map(|a| Pixel {
                    r: *a.get(0).unwrap().as_ref().unwrap(),
                    g: *a.get(1).unwrap().as_ref().unwrap(),
                    b: *a.get(2).unwrap().as_ref().unwrap(),
                })
                .collect();

            PPM {
                dims: Dimensions {
                    width: width,
                    height: height,
                },
                max_val: max_value,
                image: image,
            }
        }
    };

    Ok(image)
}
