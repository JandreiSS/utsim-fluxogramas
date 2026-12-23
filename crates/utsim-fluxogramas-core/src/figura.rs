//! A imagem da planta: PNG ou JPG, dentro do próprio desenho, em base64.

use std::io::Cursor;
use std::sync::Arc;

use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, ImageDecoder as _, ImageFormat, ImageReader, Limits};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// O maior lado guardado, em pontos da imagem; uma maior é reduzida.
const LADO: u32 = 3000;
/// O maior lado que se aceita ler.
const LADO_LIDO: u32 = 20_000;
/// Uma imagem guardada não passa disto; a que passar vira JPG.
const BYTES: usize = 8 * 1024 * 1024;

/// Os bytes do arquivo da imagem, já conferidos. Copiar é barato: os bytes são os mesmos.
#[derive(Clone)]
pub struct Figura {
    bytes: Arc<Vec<u8>>,
    pub jpeg: bool,
    pub largura: u32,
    pub altura: u32,
}

impl PartialEq for Figura {
    fn eq(&self, o: &Figura) -> bool {
        Arc::ptr_eq(&self.bytes, &o.bytes) || self.bytes == o.bytes
    }
}

impl std::fmt::Debug for Figura {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Figura({}x{})", self.largura, self.altura)
    }
}

fn limites() -> Limits {
    let mut l = Limits::default();
    l.max_image_width = Some(LADO_LIDO);
    l.max_image_height = Some(LADO_LIDO);
    l.max_alloc = Some(1 << 30);
    l
}

/// A imagem aberta e direita, como a câmera marcou.
fn abrir(bytes: &[u8]) -> Result<(DynamicImage, ImageFormat, bool), String> {
    let mut r = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let formato = r.format().ok_or("formato")?;
    r.limits(limites());
    let mut d = r.into_decoder().map_err(|e| e.to_string())?;
    let vira = d.orientation().map_err(|e| e.to_string())?;
    let mut i = DynamicImage::from_decoder(d).map_err(|e| e.to_string())?;
    let virada = vira != image::metadata::Orientation::NoTransforms;
    i.apply_orientation(vira);
    Ok((i, formato, virada))
}

impl Figura {
    /// Lê um arquivo PNG ou JPG. Uma foto é endireitada, e uma imagem grande é reduzida.
    pub fn ler(bytes: Vec<u8>) -> Result<Figura, String> {
        let (i, formato, virada) = abrir(&bytes)?;
        let jpeg = formato == ImageFormat::Jpeg;
        // O PDF leva o JPG como está, então ele precisa ser cinza ou de três cores.
        let simples =
            !jpeg || matches!(i, DynamicImage::ImageLuma8(_) | DynamicImage::ImageRgb8(_));
        let cabe = i.width().max(i.height()) <= LADO && bytes.len() <= BYTES;
        if cabe && !virada && simples {
            return Ok(Figura {
                bytes: Arc::new(bytes),
                jpeg,
                largura: i.width(),
                altura: i.height(),
            });
        }
        let i = if i.width().max(i.height()) > LADO {
            i.resize(LADO, LADO, image::imageops::FilterType::Triangle)
        } else {
            i
        };
        if !jpeg {
            let mut v = Vec::new();
            i.write_to(&mut Cursor::new(&mut v), ImageFormat::Png)
                .map_err(|e| e.to_string())?;
            if v.len() <= BYTES {
                return Ok(Figura::pronta(v, false, &i));
            }
        }
        let i = DynamicImage::ImageRgb8(em_branco(&i));
        let mut v = Vec::new();
        i.write_with_encoder(JpegEncoder::new_with_quality(&mut v, 88))
            .map_err(|e| e.to_string())?;
        Ok(Figura::pronta(v, true, &i))
    }

    fn pronta(bytes: Vec<u8>, jpeg: bool, i: &DynamicImage) -> Figura {
        Figura {
            bytes: Arc::new(bytes),
            jpeg,
            largura: i.width(),
            altura: i.height(),
        }
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Diz se são os mesmos bytes na memória.
    pub fn mesma(&self, o: &Figura) -> bool {
        Arc::ptr_eq(&self.bytes, &o.bytes)
    }

    /// Um número que identifica os bytes na memória, enquanto alguém os segura.
    pub fn chave(&self) -> usize {
        Arc::as_ptr(&self.bytes) as usize
    }

    /// A largura, a altura e os pontos em vermelho, verde e azul, sobre branco. Uma imagem
    /// com um lado maior que `lado` sai reduzida.
    pub fn rgb(&self, lado: u32) -> Option<(u32, u32, Vec<u8>)> {
        let (mut i, _, _) = abrir(&self.bytes).ok()?;
        if i.width().max(i.height()) > lado {
            i = i.resize(lado, lado, image::imageops::FilterType::Triangle);
        }
        Some((i.width(), i.height(), em_branco(&i).into_raw()))
    }

    /// Se o JPG é em tons de cinza.
    pub fn cinza(&self) -> bool {
        matches!(abrir(&self.bytes), Ok((DynamicImage::ImageLuma8(_), _, _)))
    }

    /// O endereço que leva a imagem dentro de um SVG ou de uma página.
    pub fn endereco(&self) -> String {
        let tipo = if self.jpeg { "jpeg" } else { "png" };
        format!("data:image/{tipo};base64,{}", em_base64(&self.bytes))
    }
}

/// Sem transparência: o que deixa ver o fundo fica branco.
fn em_branco(i: &DynamicImage) -> image::RgbImage {
    if !i.color().has_alpha() {
        return i.to_rgb8();
    }
    let i = i.to_rgba8();
    image::RgbImage::from_fn(i.width(), i.height(), |x, y| {
        let [r, g, b, a] = i.get_pixel(x, y).0;
        let a = u32::from(a);
        image::Rgb([r, g, b].map(|c| ((u32::from(c) * a + 255 * (255 - a)) / 255) as u8))
    })
}

const LETRAS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn em_base64(v: &[u8]) -> String {
    let mut s = String::with_capacity(v.len().div_ceil(3) * 4);
    for c in v.chunks(3) {
        let n = (u32::from(c[0]) << 16)
            | (u32::from(*c.get(1).unwrap_or(&0)) << 8)
            | u32::from(*c.get(2).unwrap_or(&0));
        for k in 0..4 {
            if k <= c.len() {
                s.push(LETRAS[(n >> (18 - 6 * k)) as usize & 63] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

fn de_base64(s: &str) -> Option<Vec<u8>> {
    let mut v = Vec::with_capacity(s.len() / 4 * 3);
    let (mut n, mut bits) = (0u32, 0);
    for b in s.bytes().filter(|b| *b != b'=' && !b.is_ascii_whitespace()) {
        let x = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        n = (n << 6) | u32::from(x);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            v.push((n >> bits) as u8);
            n &= (1 << bits) - 1;
        }
    }
    Some(v)
}

impl Serialize for Figura {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&em_base64(&self.bytes))
    }
}

/// Uma imagem estragada não impede de abrir o desenho: ela sai.
pub fn se_boa<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Figura>, D::Error> {
    let s = Option::<String>::deserialize(d)?;
    Ok(s.and_then(|s| de_base64(&s))
        .and_then(|v| Figura::ler(v).ok()))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn base64_vai_e_volta() {
        for n in 0..10 {
            let v: Vec<u8> = (0..n).map(|x| x * 29 + 7).collect();
            assert_eq!(de_base64(&em_base64(&v)).unwrap(), v);
        }
        assert_eq!(em_base64(b"Mesa"), "TWVzYQ==");
        assert_eq!(de_base64("a?b"), None);
    }

    #[test]
    fn le_png_e_jpg_e_reduz_a_grande() {
        let i = DynamicImage::ImageRgba8(image::RgbaImage::from_fn(3200, 40, |x, _| {
            image::Rgba([10, 20, 30, if x < 1600 { 0 } else { 255 }])
        }));
        let mut v = Vec::new();
        i.write_to(&mut Cursor::new(&mut v), ImageFormat::Png)
            .unwrap();
        let f = Figura::ler(v).unwrap();
        assert_eq!((f.largura, f.jpeg), (3000, false));
        let (w, h, rgb) = f.rgb(u32::MAX).unwrap();
        assert_eq!((w as usize * h as usize * 3, w), (rgb.len(), 3000));
        assert_eq!(f.rgb(500).unwrap().0, 500);
        assert_eq!(rgb[..3], [255, 255, 255]);
        assert_eq!(rgb[rgb.len() - 3..], [10, 20, 30]);
        let mut v = Vec::new();
        DynamicImage::ImageLuma8(image::GrayImage::new(30, 20))
            .write_to(&mut Cursor::new(&mut v), ImageFormat::Jpeg)
            .unwrap();
        let f = Figura::ler(v).unwrap();
        assert!(f.jpeg && f.cinza());
        assert!(f.endereco().starts_with("data:image/jpeg;base64,/9j/"));
        assert!(Figura::ler(b"nada".to_vec()).is_err());
    }
}
