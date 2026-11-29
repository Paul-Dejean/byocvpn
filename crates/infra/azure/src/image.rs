use crate::models::ImageReference;

const IMAGE_PUBLISHER: &str = "Canonical";
const IMAGE_OFFER: &str = "0001-com-ubuntu-server-jammy";
const X64_IMAGE_SKU: &str = "22_04-lts-gen2";
const ARM64_IMAGE_SKU: &str = "22_04-lts-arm64";
const IMAGE_VERSION: &str = "latest";

pub const IMAGE_GENERATION: &str = "V2";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageArchitecture {
    X64,
    Arm64,
}

impl ImageArchitecture {
    pub fn from_capability(cpu_architecture_type: &str) -> Option<Self> {
        match cpu_architecture_type {
            "x64" => Some(Self::X64),
            "Arm64" => Some(Self::Arm64),
            _ => None,
        }
    }
}

pub fn build_image_reference(architecture: ImageArchitecture) -> ImageReference {
    let sku = match architecture {
        ImageArchitecture::X64 => X64_IMAGE_SKU,
        ImageArchitecture::Arm64 => ARM64_IMAGE_SKU,
    };
    ImageReference {
        publisher: IMAGE_PUBLISHER.to_string(),
        offer: IMAGE_OFFER.to_string(),
        sku: sku.to_string(),
        version: IMAGE_VERSION.to_string(),
    }
}
