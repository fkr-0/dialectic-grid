use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Coord {
    pub x: i32,
    pub y: i32,
}

impl Coord {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub const fn offset(self, dx: i32, dy: i32) -> Self {
        Self::new(self.x + dx, self.y + dy)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum KnowledgeDomain {
    Absurdism = 0,
    Coding = 1,
    UrbanArt = 2,
    Drawing = 3,
    NinetiesRap = 4,
    Blaxploitation = 5,
    Hardboiled = 6,
    ClassicSf = 7,
    PublicKeyCrypto = 8,
}

impl KnowledgeDomain {
    pub const ALL: [Self; 9] = [
        Self::Absurdism,
        Self::Coding,
        Self::UrbanArt,
        Self::Drawing,
        Self::NinetiesRap,
        Self::Blaxploitation,
        Self::Hardboiled,
        Self::ClassicSf,
        Self::PublicKeyCrypto,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Absurdism => "absurdism/existentialism",
            Self::Coding => "CS/coding",
            Self::UrbanArt => "urban art/graffiti",
            Self::Drawing => "drawing/composition",
            Self::NinetiesRap => "1990s rap",
            Self::Blaxploitation => "blaxploitation",
            Self::Hardboiled => "hardboiled literature",
            Self::ClassicSf => "classic SF",
            Self::PublicKeyCrypto => "public-key cryptography",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u16)]
pub enum MaterialId {
    Concrete = 1,
    Brick = 2,
    InkWall = 3,
    Crate = 4,
    NeonGrid = 5,
    StudyMat = 6,
    ArchiveSteel = 7,
    CipherGlass = 8,
}

impl MaterialId {
    pub const ALL: [Self; 8] = [
        Self::Concrete,
        Self::Brick,
        Self::InkWall,
        Self::Crate,
        Self::NeonGrid,
        Self::StudyMat,
        Self::ArchiveSteel,
        Self::CipherGlass,
    ];

    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "concrete" | "floor" | "." => Some(Self::Concrete),
            "brick" | "#" => Some(Self::Brick),
            "ink" | "ink-wall" | "%" => Some(Self::InkWall),
            "crate" | "box" => Some(Self::Crate),
            "neon" | "neon-grid" => Some(Self::NeonGrid),
            "study" | "study-mat" => Some(Self::StudyMat),
            "steel" | "archive-steel" => Some(Self::ArchiveSteel),
            "cipher" | "cipher-glass" | "key-glass" => Some(Self::CipherGlass),
            _ => None,
        }
    }

    pub const fn def(self) -> MaterialDef {
        match self {
            Self::Concrete => MaterialDef {
                id: self,
                key: "concrete",
                glyph: '.',
                passable: true,
                buildable: true,
                unlock: None,
            },
            Self::Brick => MaterialDef {
                id: self,
                key: "brick",
                glyph: '#',
                passable: false,
                buildable: true,
                unlock: None,
            },
            Self::InkWall => MaterialDef {
                id: self,
                key: "ink-wall",
                glyph: '%',
                passable: false,
                buildable: true,
                unlock: Some((KnowledgeDomain::UrbanArt, 1)),
            },
            Self::Crate => MaterialDef {
                id: self,
                key: "crate",
                glyph: 'B',
                passable: false,
                buildable: true,
                unlock: Some((KnowledgeDomain::Coding, 1)),
            },
            Self::NeonGrid => MaterialDef {
                id: self,
                key: "neon-grid",
                glyph: ':',
                passable: true,
                buildable: true,
                unlock: Some((KnowledgeDomain::NinetiesRap, 1)),
            },
            Self::StudyMat => MaterialDef {
                id: self,
                key: "study-mat",
                glyph: '~',
                passable: true,
                buildable: true,
                unlock: Some((KnowledgeDomain::Drawing, 1)),
            },
            Self::ArchiveSteel => MaterialDef {
                id: self,
                key: "archive-steel",
                glyph: 'X',
                passable: false,
                buildable: false,
                unlock: None,
            },
            Self::CipherGlass => MaterialDef {
                id: self,
                key: "cipher-glass",
                glyph: '+',
                passable: true,
                buildable: true,
                unlock: Some((KnowledgeDomain::PublicKeyCrypto, 1)),
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MaterialDef {
    pub id: MaterialId,
    pub key: &'static str,
    pub glyph: char,
    pub passable: bool,
    pub buildable: bool,
    pub unlock: Option<(KnowledgeDomain, u8)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StampId {
    CypherCorner,
    StudyNook,
    TrustSigil,
}

impl StampId {
    pub fn from_key(key: &str) -> Option<Self> {
        match key.to_ascii_lowercase().as_str() {
            "cypher" | "cypher-corner" => Some(Self::CypherCorner),
            "nook" | "study-nook" => Some(Self::StudyNook),
            "trust" | "trust-sigil" | "provenance" => Some(Self::TrustSigil),
            _ => None,
        }
    }

    pub const fn key(self) -> &'static str {
        match self {
            Self::CypherCorner => "cypher-corner",
            Self::StudyNook => "study-nook",
            Self::TrustSigil => "trust-sigil",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditOperation {
    Set {
        coord: Coord,
        material: MaterialId,
    },
    Line {
        start: Coord,
        end: Coord,
        material: MaterialId,
    },
    Rectangle {
        a: Coord,
        b: Coord,
        material: MaterialId,
        filled: bool,
    },
    FloodFill {
        start: Coord,
        material: MaterialId,
    },
    Stamp {
        origin: Coord,
        stamp: StampId,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventId {
    pub node: u32,
    pub sequence: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellDelta {
    pub coord: Coord,
    pub before: MaterialId,
    pub after: MaterialId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditEvent {
    pub event_id: EventId,
    pub actor: String,
    pub base_revision: u64,
    pub revision: u64,
    /// Governance/rule-deck revision used when this edit was validated.
    ///
    /// `None` is reserved for decoding legacy federation events that predate
    /// explicit authorization provenance. New local edits always carry a
    /// concrete revision.
    pub governance_revision: Option<u64>,
    pub operation: EditOperation,
    pub changes: Vec<CellDelta>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldRules {
    pub max_edit_cells: usize,
    pub max_fill_cells: usize,
    pub protected_margin: i32,
    pub public_build: bool,
}

impl Default for WorldRules {
    fn default() -> Self {
        Self {
            max_edit_cells: 256,
            max_fill_cells: 128,
            protected_margin: 1,
            public_build: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ZonePolicy {
    Public,
    Protected,
    Claimed { owner: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZoneRule {
    pub min: Coord,
    pub max: Coord,
    pub policy: ZonePolicy,
    pub label: String,
}

impl ZoneRule {
    fn contains(&self, coord: Coord) -> bool {
        coord.x >= self.min.x
            && coord.x <= self.max.x
            && coord.y >= self.min.y
            && coord.y <= self.max.y
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Landmark {
    pub coord: Coord,
    pub glyph: char,
    pub name: &'static str,
    pub domain: KnowledgeDomain,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct World {
    width: i32,
    height: i32,
    tiles: Vec<MaterialId>,
    revision: u64,
    node_id: u32,
    next_event_sequence: u64,
    pub rules: WorldRules,
    pub zones: Vec<ZoneRule>,
    pub landmarks: Vec<Landmark>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FederationWorldSnapshot {
    pub width: i32,
    pub height: i32,
    pub tiles: Vec<MaterialId>,
    pub revision: u64,
    pub node_id: u32,
    pub next_event_sequence: u64,
    pub rules: WorldRules,
    pub zones: Vec<ZoneRule>,
}

impl World {
    pub fn new(width: i32, height: i32, material: MaterialId, node_id: u32) -> Self {
        assert!(width > 2 && height > 2, "world must have an interior");
        let len = usize::try_from(width * height).expect("world dimensions fit usize");
        Self {
            width,
            height,
            tiles: vec![material; len],
            revision: 0,
            node_id,
            next_event_sequence: 1,
            rules: WorldRules::default(),
            zones: Vec::new(),
            landmarks: Vec::new(),
        }
    }

    pub fn starter() -> Self {
        let mut world = Self::new(48, 20, MaterialId::Concrete, 1);

        for x in 0..world.width {
            world.set_raw(Coord::new(x, 0), MaterialId::ArchiveSteel);
            world.set_raw(Coord::new(x, world.height - 1), MaterialId::ArchiveSteel);
        }
        for y in 0..world.height {
            world.set_raw(Coord::new(0, y), MaterialId::ArchiveSteel);
            world.set_raw(Coord::new(world.width - 1, y), MaterialId::ArchiveSteel);
        }

        // Cypher Yard: a central passable plaza with original boom-bap/graffiti atmosphere.
        for y in 7..13 {
            for x in 16..32 {
                world.set_raw(Coord::new(x, y), MaterialId::NeonGrid);
            }
        }
        for y in 2..18 {
            if !matches!(y, 5 | 10 | 15) {
                world.set_raw(Coord::new(14, y), MaterialId::InkWall);
            }
            if !matches!(y, 4 | 11 | 16) {
                world.set_raw(Coord::new(33, y), MaterialId::Brick);
            }
        }
        for coord in [
            Coord::new(8, 5),
            Coord::new(9, 5),
            Coord::new(26, 4),
            Coord::new(39, 13),
        ] {
            world.set_raw(coord, MaterialId::Crate);
        }

        world.zones.push(ZoneRule {
            min: Coord::new(35, 2),
            max: Coord::new(45, 5),
            policy: ZonePolicy::Protected,
            label: "Archive Booth / governance-protected seed zone".into(),
        });

        world.landmarks = vec![
            Landmark {
                coord: Coord::new(4, 3),
                glyph: 'A',
                name: "Absurdist Steps",
                domain: KnowledgeDomain::Absurdism,
            },
            Landmark {
                coord: Coord::new(10, 14),
                glyph: 'C',
                name: "Opcode Arcade",
                domain: KnowledgeDomain::Coding,
            },
            Landmark {
                coord: Coord::new(18, 9),
                glyph: 'G',
                name: "Cypher Wall",
                domain: KnowledgeDomain::UrbanArt,
            },
            Landmark {
                coord: Coord::new(23, 15),
                glyph: 'D',
                name: "Lineweight Lab",
                domain: KnowledgeDomain::Drawing,
            },
            Landmark {
                coord: Coord::new(28, 9),
                glyph: 'R',
                name: "Breakbeat Commons",
                domain: KnowledgeDomain::NinetiesRap,
            },
            Landmark {
                coord: Coord::new(38, 8),
                glyph: 'B',
                name: "Reel House",
                domain: KnowledgeDomain::Blaxploitation,
            },
            Landmark {
                coord: Coord::new(42, 14),
                glyph: 'H',
                name: "Raincoat Office",
                domain: KnowledgeDomain::Hardboiled,
            },
            Landmark {
                coord: Coord::new(40, 3),
                glyph: 'S',
                name: "Orbit Archive",
                domain: KnowledgeDomain::ClassicSf,
            },
            Landmark {
                coord: Coord::new(36, 16),
                glyph: 'K',
                name: "Key Exchange Lab",
                domain: KnowledgeDomain::PublicKeyCrypto,
            },
        ];

        world
    }

    pub const fn width(&self) -> i32 {
        self.width
    }

    pub const fn height(&self) -> i32 {
        self.height
    }

    pub const fn revision(&self) -> u64 {
        self.revision
    }

    pub(crate) fn federation_snapshot(&self) -> FederationWorldSnapshot {
        FederationWorldSnapshot {
            width: self.width,
            height: self.height,
            tiles: self.tiles.clone(),
            revision: self.revision,
            node_id: self.node_id,
            next_event_sequence: self.next_event_sequence,
            rules: self.rules,
            zones: self.zones.clone(),
        }
    }

    pub(crate) fn from_federation_snapshot(
        snapshot: FederationWorldSnapshot,
    ) -> Result<Self, &'static str> {
        let starter = Self::starter();
        if snapshot.width != starter.width || snapshot.height != starter.height {
            return Err("snapshot world dimensions do not match the local world schema");
        }
        let expected_len = usize::try_from(snapshot.width * snapshot.height)
            .map_err(|_| "snapshot world dimensions overflow")?;
        if snapshot.tiles.len() != expected_len {
            return Err("snapshot tile count does not match world dimensions");
        }
        if snapshot.next_event_sequence == 0 {
            return Err("snapshot world event sequence must start at one");
        }
        if !(1..=4096).contains(&snapshot.rules.max_edit_cells)
            || !(1..=4096).contains(&snapshot.rules.max_fill_cells)
            || !(0..=8).contains(&snapshot.rules.protected_margin)
        {
            return Err("snapshot world rules are outside supported bounds");
        }
        for zone in &snapshot.zones {
            if zone.min.x > zone.max.x
                || zone.min.y > zone.max.y
                || !starter.in_bounds(zone.min)
                || !starter.in_bounds(zone.max)
            {
                return Err("snapshot zone is outside the world schema");
            }
        }

        let mut world = starter;
        world.tiles = snapshot.tiles;
        world.revision = snapshot.revision;
        world.node_id = snapshot.node_id;
        world.next_event_sequence = snapshot.next_event_sequence;
        world.rules = snapshot.rules;
        world.zones = snapshot.zones;
        Ok(world)
    }

    pub fn tile(&self, coord: Coord) -> Option<MaterialId> {
        self.index(coord).map(|idx| self.tiles[idx])
    }

    pub fn is_passable(&self, coord: Coord) -> bool {
        self.tile(coord).is_some_and(|tile| tile.def().passable)
    }

    pub fn can_actor_edit(&self, actor: &str, coord: Coord) -> bool {
        if !self.in_bounds(coord) {
            return false;
        }
        let margin = self.rules.protected_margin;
        if coord.x < margin
            || coord.y < margin
            || coord.x >= self.width - margin
            || coord.y >= self.height - margin
        {
            return false;
        }
        for zone in &self.zones {
            if zone.contains(coord) {
                return match &zone.policy {
                    ZonePolicy::Public => true,
                    ZonePolicy::Protected => false,
                    ZonePolicy::Claimed { owner } => owner == actor,
                };
            }
        }
        self.rules.public_build
    }

    pub fn apply_edit(
        &mut self,
        actor: &str,
        operation: EditOperation,
        occupied: &[Coord],
    ) -> Result<EditEvent, EditError> {
        self.apply_edit_authorized(actor, operation, occupied, 0)
    }

    pub fn apply_edit_authorized(
        &mut self,
        actor: &str,
        operation: EditOperation,
        occupied: &[Coord],
        governance_revision: u64,
    ) -> Result<EditEvent, EditError> {
        let proposals = self.expand_operation(&operation)?;
        if proposals.len() > self.rules.max_edit_cells {
            return Err(EditError::TooLarge {
                requested: proposals.len(),
                limit: self.rules.max_edit_cells,
            });
        }

        let mut changes = Vec::with_capacity(proposals.len());
        for (coord, material) in proposals {
            if !self.can_actor_edit(actor, coord) {
                return Err(EditError::Forbidden(coord));
            }
            let def = material.def();
            if !def.buildable {
                return Err(EditError::MaterialNotBuildable(material));
            }
            if occupied.contains(&coord) && !def.passable {
                return Err(EditError::Occupied(coord));
            }
            let before = self.tile(coord).ok_or(EditError::OutOfBounds(coord))?;
            if before != material {
                changes.push(CellDelta {
                    coord,
                    before,
                    after: material,
                });
            }
        }

        if changes.is_empty() {
            return Err(EditError::NoChange);
        }

        let base_revision = self.revision;
        for delta in &changes {
            self.set_raw(delta.coord, delta.after);
        }
        self.revision += 1;
        let event_id = EventId {
            node: self.node_id,
            sequence: self.next_event_sequence,
        };
        self.next_event_sequence += 1;

        Ok(EditEvent {
            event_id,
            actor: actor.to_string(),
            base_revision,
            revision: self.revision,
            governance_revision: Some(governance_revision),
            operation,
            changes,
        })
    }

    pub fn apply_delta(&mut self, event: &EditEvent) -> Result<(), DeltaError> {
        if event.base_revision != self.revision || event.revision != self.revision + 1 {
            return Err(DeltaError::RevisionMismatch {
                local: self.revision,
                base: event.base_revision,
                incoming: event.revision,
            });
        }

        let mut seen = BTreeSet::new();
        for delta in &event.changes {
            if !seen.insert(delta.coord) {
                return Err(DeltaError::DuplicateCell(delta.coord));
            }
            let local = self
                .tile(delta.coord)
                .ok_or(DeltaError::OutOfBounds(delta.coord))?;
            if local != delta.before {
                return Err(DeltaError::StateMismatch {
                    coord: delta.coord,
                    local,
                    expected: delta.before,
                });
            }
        }

        for delta in &event.changes {
            self.set_raw(delta.coord, delta.after);
        }
        self.revision = event.revision;
        if event.event_id.node == self.node_id {
            self.next_event_sequence = self
                .next_event_sequence
                .max(event.event_id.sequence.saturating_add(1));
        }
        Ok(())
    }

    fn expand_operation(
        &self,
        operation: &EditOperation,
    ) -> Result<BTreeMap<Coord, MaterialId>, EditError> {
        let mut out = BTreeMap::new();
        match *operation {
            EditOperation::Set { coord, material } => {
                self.require_buildable_coord(coord)?;
                out.insert(coord, material);
            }
            EditOperation::Line {
                start,
                end,
                material,
            } => {
                self.require_buildable_coord(start)?;
                self.require_buildable_coord(end)?;
                for coord in line_points(start, end) {
                    out.insert(coord, material);
                    if out.len() > self.rules.max_edit_cells {
                        return Err(EditError::TooLarge {
                            requested: out.len(),
                            limit: self.rules.max_edit_cells,
                        });
                    }
                }
            }
            EditOperation::Rectangle {
                a,
                b,
                material,
                filled,
            } => {
                self.require_buildable_coord(a)?;
                self.require_buildable_coord(b)?;
                let min_x = a.x.min(b.x);
                let max_x = a.x.max(b.x);
                let min_y = a.y.min(b.y);
                let max_y = a.y.max(b.y);
                for y in min_y..=max_y {
                    for x in min_x..=max_x {
                        if filled || x == min_x || x == max_x || y == min_y || y == max_y {
                            out.insert(Coord::new(x, y), material);
                            if out.len() > self.rules.max_edit_cells {
                                return Err(EditError::TooLarge {
                                    requested: out.len(),
                                    limit: self.rules.max_edit_cells,
                                });
                            }
                        }
                    }
                }
            }
            EditOperation::FloodFill { start, material } => {
                self.require_buildable_coord(start)?;
                let source = self.tile(start).ok_or(EditError::OutOfBounds(start))?;
                if source == material {
                    return Err(EditError::NoChange);
                }
                let mut queue = VecDeque::from([start]);
                let mut visited = BTreeSet::new();
                while let Some(coord) = queue.pop_front() {
                    if !visited.insert(coord) || self.tile(coord) != Some(source) {
                        continue;
                    }
                    out.insert(coord, material);
                    if out.len() > self.rules.max_fill_cells {
                        return Err(EditError::TooLarge {
                            requested: out.len(),
                            limit: self.rules.max_fill_cells,
                        });
                    }
                    // Fixed neighbor order makes expansion deterministic across nodes.
                    for next in [
                        coord.offset(0, -1),
                        coord.offset(-1, 0),
                        coord.offset(1, 0),
                        coord.offset(0, 1),
                    ] {
                        if self.in_bounds(next) && !visited.contains(&next) {
                            queue.push_back(next);
                        }
                    }
                }
            }
            EditOperation::Stamp { origin, stamp } => {
                self.require_buildable_coord(origin)?;
                for (dx, dy, material) in stamp_cells(stamp) {
                    let coord = origin.offset(dx, dy);
                    self.require_buildable_coord(coord)?;
                    out.insert(coord, material);
                }
            }
        }
        Ok(out)
    }

    fn require_buildable_coord(&self, coord: Coord) -> Result<(), EditError> {
        if self.in_bounds(coord) {
            Ok(())
        } else {
            Err(EditError::OutOfBounds(coord))
        }
    }

    fn in_bounds(&self, coord: Coord) -> bool {
        coord.x >= 0 && coord.y >= 0 && coord.x < self.width && coord.y < self.height
    }

    fn index(&self, coord: Coord) -> Option<usize> {
        if !self.in_bounds(coord) {
            return None;
        }
        usize::try_from(coord.y * self.width + coord.x).ok()
    }

    fn set_raw(&mut self, coord: Coord, material: MaterialId) {
        if let Some(idx) = self.index(coord) {
            self.tiles[idx] = material;
        }
    }
}

fn stamp_cells(stamp: StampId) -> Vec<(i32, i32, MaterialId)> {
    match stamp {
        StampId::CypherCorner => vec![
            (0, 0, MaterialId::InkWall),
            (1, 0, MaterialId::InkWall),
            (2, 0, MaterialId::InkWall),
            (0, 1, MaterialId::InkWall),
            (1, 1, MaterialId::NeonGrid),
            (2, 1, MaterialId::NeonGrid),
        ],
        StampId::StudyNook => vec![
            (0, 0, MaterialId::Brick),
            (1, 0, MaterialId::Brick),
            (2, 0, MaterialId::Brick),
            (0, 1, MaterialId::Brick),
            (1, 1, MaterialId::StudyMat),
            (2, 1, MaterialId::Brick),
        ],
        StampId::TrustSigil => vec![
            (0, 0, MaterialId::InkWall),
            (1, 0, MaterialId::CipherGlass),
            (2, 0, MaterialId::InkWall),
            (0, 1, MaterialId::CipherGlass),
            (1, 1, MaterialId::CipherGlass),
            (2, 1, MaterialId::CipherGlass),
        ],
    }
}

fn line_points(start: Coord, end: Coord) -> Vec<Coord> {
    let mut points = Vec::new();
    let mut x = start.x;
    let mut y = start.y;
    let dx = (end.x - start.x).abs();
    let sx = if start.x < end.x { 1 } else { -1 };
    let dy = -(end.y - start.y).abs();
    let sy = if start.y < end.y { 1 } else { -1 };
    let mut err = dx + dy;
    loop {
        points.push(Coord::new(x, y));
        if x == end.x && y == end.y {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
    points
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditError {
    OutOfBounds(Coord),
    Forbidden(Coord),
    Occupied(Coord),
    MaterialNotBuildable(MaterialId),
    TooLarge { requested: usize, limit: usize },
    NoChange,
}

impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfBounds(coord) => {
                write!(f, "coordinate {},{} is outside the grid", coord.x, coord.y)
            }
            Self::Forbidden(coord) => write!(f, "build rule blocks {},{}", coord.x, coord.y),
            Self::Occupied(coord) => write!(
                f,
                "solid tile would trap an occupant at {},{}",
                coord.x, coord.y
            ),
            Self::MaterialNotBuildable(material) => write!(
                f,
                "{} is world-owned and cannot be placed",
                material.def().key
            ),
            Self::TooLarge { requested, limit } => {
                write!(f, "edit touches {requested} cells; rule limit is {limit}")
            }
            Self::NoChange => write!(f, "edit would not change world state"),
        }
    }
}

impl std::error::Error for EditError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeltaError {
    RevisionMismatch {
        local: u64,
        base: u64,
        incoming: u64,
    },
    DuplicateCell(Coord),
    OutOfBounds(Coord),
    StateMismatch {
        coord: Coord,
        local: MaterialId,
        expected: MaterialId,
    },
}

impl fmt::Display for DeltaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RevisionMismatch {
                local,
                base,
                incoming,
            } => write!(
                f,
                "delta revision mismatch: local={local} base={base} incoming={incoming}"
            ),
            Self::DuplicateCell(coord) => write!(f, "delta repeats cell {},{}", coord.x, coord.y),
            Self::OutOfBounds(coord) => {
                write!(f, "delta cell {},{} is outside the grid", coord.x, coord.y)
            }
            Self::StateMismatch {
                coord,
                local,
                expected,
            } => write!(
                f,
                "delta precondition failed at {},{}: local={} expected={}",
                coord.x,
                coord.y,
                local.def().key,
                expected.def().key
            ),
        }
    }
}

impl std::error::Error for DeltaError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_points_are_deterministic_and_include_endpoints() {
        let points = line_points(Coord::new(2, 2), Coord::new(6, 4));
        assert_eq!(points.first(), Some(&Coord::new(2, 2)));
        assert_eq!(points.last(), Some(&Coord::new(6, 4)));
        assert_eq!(points, line_points(Coord::new(2, 2), Coord::new(6, 4)));
    }

    #[test]
    fn protected_margin_is_not_editable() {
        let world = World::starter();
        assert!(!world.can_actor_edit("guest", Coord::new(0, 3)));
        assert!(world.can_actor_edit("guest", Coord::new(3, 3)));
    }
}
