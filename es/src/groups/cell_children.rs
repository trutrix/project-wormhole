use crate::{dev::*, groups::{cell_persistent_children::CellPersistentChildren, cell_temporary_children::CellTemporaryChildren}, records::all::{ActorReference, Landscape, NavigationMesh, PlacedGrenade, PlacedMissle, PlayerHazard, RecordReference}};

// ====================================================================================================

#[derive(Debug)]
pub struct CellChildren {
    pub header: GroupHeader,
    pub persistent_children: Option<CellPersistentChildren>,
    pub temporary_children: Option<CellTemporaryChildren>,
    /// Only used by games before Fallout 4. In Fallout 4 this kind of group belongs to quests.
    pub visible_distant_children: Option<Group<CellChildItem>>
}

// ====================================================================================================

// Implement nom_derive::Parse
impl Parse<&[u8]> for CellChildren {
    fn parse(i: &[u8]) -> IResult<&[u8], Self, nom::error::Error<&[u8]>> {

        let (i, (header, raw)) = alloc_group(i)?;

        let mut children = Self {
            header,
            persistent_children: None,
            temporary_children: None,
            visible_distant_children: None
        };

        let mut raw = raw;
        while !raw.is_empty() {
            let (_, next_header) = GroupHeader::parse(raw)?;

            match next_header.label {
                GroupLabel::CellPersistentChildren(_) => {
                    let (rest, group) = CellPersistentChildren::parse(raw)?;
                    children.persistent_children = Some(group);
                    raw = rest;
                }
                GroupLabel::CellTemporaryChildren(_) => {
                    let (rest, group) = CellTemporaryChildren::parse(raw)?;
                    children.temporary_children = Some(group);
                    raw = rest;
                }
                GroupLabel::CellVisibleDistantChildren(_) => {
                    let (rest, group) = Group::parse(raw)?;
                    children.visible_distant_children = Some(group);
                    raw = rest;
                }
                _ => return Err(nom::Err::Error(nom::error::Error::new(raw, nom::error::ErrorKind::Switch)))
            }
        }

        Ok((i, children))
    }
}

// ====================================================================================================

#[derive(Debug)]
pub enum CellChildItem {
    ItemReference(RecordReference),
    Landscape(Landscape),
    ActorReference(ActorReference),
    NavigationMesh(NavigationMesh),
    PlayerHazard(PlayerHazard),
    PlacedGrenade(PlacedGrenade),
    PlacedMissle(PlacedMissle),
    /// A placed object with no definition yet, such as a placed flame or beam
    Unhandled(Record<RawBytes>)
}

// ====================================================================================================

impl Parse<&[u8]> for CellChildItem {
    fn parse(i: &[u8]) -> IResult<&[u8], Self, nom::error::Error<&[u8]>> {
        let (_, header) = RecordHeader::parse(i)?;

        match &header.iden.0{
            b"REFR" => {
                let (i, reference) = RecordReference::parse(i)?;
                Ok((i, CellChildItem::ItemReference(reference)))
            }
            b"LAND" => {
                let (i, landscape) = Landscape::parse(i)?;
                Ok((i, CellChildItem::Landscape(landscape)))
            }
            b"ACHR" => {
                let (i, actor_ref) = ActorReference::parse(i)?;
                Ok((i, CellChildItem::ActorReference(actor_ref)))
            }
            b"NAVM" => {
                let (i, nav_mesh) = NavigationMesh::parse(i)?;
                Ok((i, CellChildItem::NavigationMesh(nav_mesh)))
            }
            b"PHZD" => {
                let (i, phzd) = PlayerHazard::parse(i)?;
                Ok((i, CellChildItem::PlayerHazard(phzd)))
            }
            b"PGRE" => {
                let (i, pgre) = PlacedGrenade::parse(i)?;
                Ok((i, CellChildItem::PlacedGrenade(pgre)))
            }
            b"PMIS" => {
                let (i, pmis) = PlacedMissle::parse(i)?;
                Ok((i, CellChildItem::PlacedMissle(pmis)))
            }
            _ => {
                let (i, record) = Record::parse(i)?;
                Ok((i, CellChildItem::Unhandled(record)))
            }
        }
    }
}


// ====================================================================================================


/// This is a type alias because the existence of the CellChildren group implies at least one sub group exists under it
pub type RawCellChildren<'es> = Group<Group<RawRecord<'es>>>;