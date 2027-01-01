use crate::dev::*;

define_record3! {
    "iden": b"STAT";
    "name": Static;
    "fields": [
        EditorId;
        ModelData;
        PreviewTransform;
        VirtualMachineAdapter;
        ObjectBounds;
        FullName;
        Properties;
        b"NVNM", NavigationMesh, RawBytes;
        b"MNAM", DistantLOD, DistantLodModels;
        b"DNAM", DirectionalMaterial, StaticDirectionalMaterial;
        b"FTYP", ForcedLocationRefType, FormId;
    ]
}


#[derive(Debug, NomLE, PartialEq)]
pub struct StaticDirectionalMaterial {
    pub max_angle: f32,
    pub material: FormId,
    pub leaf_amplitude: Option<f32>,
    pub leaf_frequency: Option<f32>
}

/// Model paths for each distant LOD level. Each one takes 260 bytes, padded with zeros.
#[derive(Debug, PartialEq)]
pub struct DistantLodModels(pub Vec<String>);

impl Parse<&[u8]> for DistantLodModels {
    fn parse(i: &[u8]) -> IResult<&[u8], Self> {
        let paths = i.chunks_exact(260).map(|chunk| {
            let end = chunk.iter().position(|b| *b == 0).unwrap_or(chunk.len());
            String::from_utf8_lossy(&chunk[..end]).to_string()
        }).collect();
        Ok((&i[i.len() - i.len() % 260..], Self(paths)))
    }
}
