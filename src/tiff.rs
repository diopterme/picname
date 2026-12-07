//! TIFF 계열(ARW·DNG·CR2·NEF·RW2·ORF·TIFF)에서 필요한 태그만 읽는다.
//! RAW 는 수십~수백 MB 라서 파일 전체를 읽는 라이브러리는 NAS 에서 너무 느리다.
use std::io::{self, Read, Seek, SeekFrom};

const MAKE: u16 = 0x010F;
const MODEL: u16 = 0x0110;
const EXIF_IFD: u16 = 0x8769;
const DATE_ORIGINAL: u16 = 0x9003;
const DATE_DIGITIZED: u16 = 0x9004;
const TYPE_ASCII: u16 = 2;
const MAX_TEXT: u32 = 256;

#[derive(Debug, Default)]
pub struct TiffTags {
    pub date: Option<String>,
    pub make: Option<String>,
    pub model: Option<String>,
}

struct Reader<R> {
    inner: R,
    little: bool,
}

impl<R: Read + Seek> Reader<R> {
    fn u16(&self, b: &[u8]) -> u16 {
        let b = [b[0], b[1]];
        if self.little {
            u16::from_le_bytes(b)
        } else {
            u16::from_be_bytes(b)
        }
    }

    fn u32(&self, b: &[u8]) -> u32 {
        let b = [b[0], b[1], b[2], b[3]];
        if self.little {
            u32::from_le_bytes(b)
        } else {
            u32::from_be_bytes(b)
        }
    }

    fn bytes(&mut self, offset: u32, len: usize) -> io::Result<Vec<u8>> {
        let mut buf = vec![0; len];
        self.inner.seek(SeekFrom::Start(offset.into()))?;
        self.inner.read_exact(&mut buf)?;
        Ok(buf)
    }

    /// 한 IFD 의 항목(각 12바이트)을 모두 읽는다.
    fn entries(&mut self, offset: u32) -> io::Result<Vec<[u8; 12]>> {
        let head = self.bytes(offset, 2)?;
        let count = usize::from(self.u16(&head));
        let body = self.bytes(offset.saturating_add(2), count * 12)?;
        Ok(body.as_chunks::<12>().0.to_vec())
    }

    fn text(&mut self, entry: &[u8; 12]) -> io::Result<Option<String>> {
        let len = self.u32(&entry[4..8]);
        if self.u16(&entry[2..4]) != TYPE_ASCII || len > MAX_TEXT {
            return Ok(None);
        }
        let raw = if len <= 4 {
            entry[8..8 + len as usize].to_vec()
        } else {
            self.bytes(self.u32(&entry[8..12]), len as usize)?
        };
        let text = String::from_utf8_lossy(&raw);
        let text = text.split('\0').next().unwrap_or_default().trim();
        Ok((!text.is_empty()).then(|| text.to_string()))
    }

    fn find_text(&mut self, entries: &[[u8; 12]], tag: u16) -> io::Result<Option<String>> {
        match entries.iter().find(|e| self.u16(&e[0..2]) == tag).copied() {
            Some(entry) => self.text(&entry),
            None => Ok(None),
        }
    }
}

pub fn read<R: Read + Seek>(mut inner: R) -> io::Result<TiffTags> {
    let mut head = [0; 8];
    inner.seek(SeekFrom::Start(0))?;
    inner.read_exact(&mut head)?;
    // 매직 넘버(42)는 검사하지 않는다: RW2 와 ORF 는 다른 값을 쓰지만 구조는 같다.
    let mut r = Reader {
        inner,
        little: &head[0..2] == b"II",
    };
    let first = r.u32(&head[4..8]);
    let ifd0 = r.entries(first)?;
    if ifd0.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "손상된 파일"));
    }
    let exif_at = ifd0
        .iter()
        .find(|e| r.u16(&e[0..2]) == EXIF_IFD)
        .map(|e| r.u32(&e[8..12]));
    let exif = match exif_at {
        Some(offset) => r.entries(offset)?,
        None => Vec::new(),
    };
    let mut date = None;
    for (entries, tag) in [
        (&exif, DATE_ORIGINAL),
        (&ifd0, DATE_ORIGINAL),
        (&exif, DATE_DIGITIZED),
    ] {
        if date.is_none() {
            date = r.find_text(entries, tag)?;
        }
    }
    Ok(TiffTags {
        date,
        make: r.find_text(&ifd0, MAKE)?,
        model: r.find_text(&ifd0, MODEL)?,
    })
}
