//! iDotMatrix BLE protocol: command framing and static image upload packets.

use crc32fast::hash as crc32;

pub const CHUNK_SIZE: usize = 4096;
pub const STATIC_IMAGE_HEADER_SIZE: usize = 16;
pub const STATIC_IMAGE_TYPE: u8 = 2;
pub const INDEX_SHOW_NOW: u8 = 13;
pub const DEFAULT_DISPLAY_TIME_SECONDS: u16 = 5;

pub const BRIGHTNESS: (u8, u8) = (4, 0x80);

/// Builds a command message: little-endian length, opcode, subcommand, payload.
pub fn build_command(opcode: u8, subcommand: u8, payload: &[u8]) -> Vec<u8> {
    let length = (4 + payload.len()) as u16;
    let mut data = Vec::with_capacity(length as usize);
    data.extend_from_slice(&length.to_le_bytes());
    data.push(opcode);
    data.push(subcommand);
    data.extend_from_slice(payload);
    data
}

pub fn brightness_command(percent: u8) -> Vec<u8> {
    build_command(BRIGHTNESS.0, BRIGHTNESS.1, &[percent])
}

/// Splits a static image (PNG bytes or raw RGB) into 4K protocol chunks, each with its 16-byte header.
pub fn static_image_chunks(image_data: &[u8]) -> Vec<Vec<u8>> {
    let total_length = (image_data.len() as u32).to_le_bytes();
    let crc = crc32(image_data).to_le_bytes();

    image_data
        .chunks(CHUNK_SIZE)
        .enumerate()
        .map(|(index, chunk)| {
            let mut header = [0u8; STATIC_IMAGE_HEADER_SIZE];
            let packet_length = (chunk.len() + STATIC_IMAGE_HEADER_SIZE) as u16;
            header[0..2].copy_from_slice(&packet_length.to_le_bytes());
            header[2] = STATIC_IMAGE_TYPE;
            header[3] = 0;
            header[4] = if index > 0 { 2 } else { 0 };
            header[5..9].copy_from_slice(&total_length);
            header[9..13].copy_from_slice(&crc);
            header[13..15].copy_from_slice(&DEFAULT_DISPLAY_TIME_SECONDS.to_le_bytes());
            header[15] = INDEX_SHOW_NOW;

            let mut packet = Vec::with_capacity(STATIC_IMAGE_HEADER_SIZE + chunk.len());
            packet.extend_from_slice(&header);
            packet.extend_from_slice(chunk);
            packet
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UploadStatus {
    Next,
    Finished,
    Error,
}

/// Parses an upload acknowledgement notification (`05 00 <type> 00 <status>`).
pub fn parse_upload_notification(data: &[u8]) -> Option<UploadStatus> {
    if data.len() < 5 || data[0] != 5 || data[1] != 0 || data[3] != 0 {
        return None;
    }
    match (data[2], data[4]) {
        (STATIC_IMAGE_TYPE, 1) => Some(UploadStatus::Next),
        (STATIC_IMAGE_TYPE, 3) => Some(UploadStatus::Finished),
        (STATIC_IMAGE_TYPE, 0 | 2) => Some(UploadStatus::Error),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brightness_command_frames_length_and_payload() {
        assert_eq!(brightness_command(40), vec![5, 0, 4, 0x80, 40]);
    }

    #[test]
    fn static_image_chunks_have_header_and_crc() {
        let data = vec![7u8; CHUNK_SIZE + 10];
        let chunks = static_image_chunks(&data);
        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[0].len(), STATIC_IMAGE_HEADER_SIZE + CHUNK_SIZE);
        assert_eq!(chunks[1].len(), STATIC_IMAGE_HEADER_SIZE + 10);
        assert_eq!(&chunks[0][0..2], &((CHUNK_SIZE + STATIC_IMAGE_HEADER_SIZE) as u16).to_le_bytes());
        assert_eq!(chunks[0][2], STATIC_IMAGE_TYPE);
        assert_eq!(chunks[0][4], 0);
        assert_eq!(chunks[1][4], 2);
        assert_eq!(&chunks[0][5..9], &(data.len() as u32).to_le_bytes());
        assert_eq!(&chunks[0][9..13], &crc32(&data).to_le_bytes());
        assert_eq!(chunks[0][15], INDEX_SHOW_NOW);
    }

    #[test]
    fn parses_upload_notifications() {
        assert_eq!(parse_upload_notification(&[5, 0, 2, 0, 1]), Some(UploadStatus::Next));
        assert_eq!(parse_upload_notification(&[5, 0, 2, 0, 3]), Some(UploadStatus::Finished));
        assert_eq!(parse_upload_notification(&[5, 0, 2, 0, 2]), Some(UploadStatus::Error));
        assert_eq!(parse_upload_notification(&[5, 0, 4, 0x80, 1]), None);
    }
}
