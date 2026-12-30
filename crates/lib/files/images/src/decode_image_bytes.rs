use craft_image_codecs::{CodecError, DecodeOptions, Image, Limits};

/// The most bytes one decoded image may take: the `image` crate's default allocation limit, which
/// decoding here had before it moved to craft-image-codecs. That crate's own default (8 GiB on
/// 64-bit targets) is sized for a document editor, so without this a small file that a command
/// hands us can ask for gigabytes.
const MAX_DECODED_IMAGE_BYTES: u64 = 512 * 1024 * 1024;

/// Decode image bytes that come from outside the app, refusing an image whose pixels would take
/// more than `MAX_DECODED_IMAGE_BYTES`. craft-image-codecs checks the size the file declares
/// against the limit before it allocates the pixels.
pub fn decode_image_bytes(arbitrary_image_bytes: &[u8]) -> Result<Image, CodecError> {
  let limits = Limits { max_alloc: MAX_DECODED_IMAGE_BYTES, ..Limits::default() };
  craft_image_codecs::decode_with(arbitrary_image_bytes, &DecodeOptions { limits, ..DecodeOptions::default() })
}
