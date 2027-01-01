use crate::dev::*;

define_record3! {
    "iden": b"LAND"; 
    "name": Landscape;
    "fields": [
        b"VHGT", VertexHeight, VertexHeightData;
        b"VNML", VertexNormals, RawBytes;
        b"VCLR", VertexColors, RawBytes;
        b"DATA", DATA, u32;
        b"BTXT", BaseTexture, LandTextureLayer;
        b"ATXT", AdditionalTexture, LandTextureLayer;
        b"VTXT", VTXT, Vec<LandTextureOpacity>;
        b"MPCD", HiResHeightmap, RawBytes;
    ]
}


#[derive(NomLE, PartialEq)]
pub struct VertexHeightData {
    pub offset: f32,
    pub gradient: [[i8;33];33],
    _filler: [i8;3]
}

impl std::fmt::Debug for VertexHeightData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "VertexHeightData {{ offset: {}, gradient: too verbose }}", self.offset)
    }
}

impl VertexHeightData {

}

#[derive(Debug, NomLE, PartialEq)]
pub struct LandTextureLayer {
    pub texture: FormId,
    pub quadrant: u8,
    pub unused: u8,
    pub layer: i16,
}

#[derive(Debug, NomLE, PartialEq)]
pub struct LandTextureOpacity {
    pub position: u16,
    pub unused: u16,
    pub opacity: f32,
}
