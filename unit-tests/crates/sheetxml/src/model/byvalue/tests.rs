use diacraft_doc::{Cell, Value};

use super::*;

/// A small generator of numbers, for a run that is the same each time.
struct Numbers(u64);

impl Numbers {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(n).unwrap()).unwrap()
    }
}

impl<'a> Classifier<'a> {
    fn colliding() -> Classifier<'a> {
        Classifier { collide: crate::fault::Collide(true), ..Classifier::new() }
    }
}

fn section(y: &str) -> Arc<Section> {
    let mut s = Section::new("Geometry", Some(0));
    let mut row = Row { ix: Some(1), ..Row::default() };
    row.cells.insert("Y".into(), Cell::constant(Value::from_text(y)));
    s.rows.push(Arc::new(row));
    Arc::new(s)
}

fn sheet_with(sections: Vec<Arc<Section>>) -> Arc<Sheet> {
    Arc::new(Sheet { sections, ..Sheet::default() })
}

#[test]
fn the_comparison_and_not_the_key_decides_when_every_key_agrees() {
    // Eight different sections and their repeats, all under one key: each repeat is in the class of its own twin and in no other's, as far as the key has room, and no
    // class ever holds two sections that differ.
    let originals: Vec<Arc<Section>> = (0..8).map(|i| section(&i.to_string())).collect();
    let twins: Vec<Arc<Section>> = (0..8).map(|i| section(&i.to_string())).collect();
    let mut classes = Classifier::colliding();
    let sheets: Vec<Arc<Sheet>> = originals.iter().chain(&twins).map(|s| sheet_with(vec![Arc::clone(s)])).collect();
    for s in &sheets {
        classes.place(s);
    }
    let by = |s: &Arc<Section>| {
        let addr = Arc::as_ptr(s).addr();
        classes.by_addr.get(&addr).copied().unwrap()
    };
    // Whatever the class of two sections, they are equal when the classes are.
    let all: Vec<&Arc<Section>> = originals.iter().chain(&twins).collect();
    for a in &all {
        for b in &all {
            if by(a) == by(b) {
                assert_eq!(***a, ***b, "one class, two different sections");
            }
        }
    }
    // The first four distinct units (the room of a key) are shared with their twins; the others are not entered and are each their own class.
    for i in 0..BUCKET_MAX {
        assert_eq!(by(&originals[i]), by(&twins[i]), "unit {i}");
    }
    for i in BUCKET_MAX..8 {
        assert_ne!(by(&originals[i]), by(&twins[i]), "unit {i} was past the key's room");
    }
}

#[test]
fn two_sheets_are_equal_only_when_their_raw_attributes_and_their_kept_nodes_are() {
    // The attributes a sheet's element had that the model has no field for, and the nodes it kept, are part of what it is. Each is a guard of its own:
    // two sheets that differ only in one of them are two sheets, though their keys (which do not hash them) agree.
    let plain = Sheet::default();
    let mut raw = Sheet::default();
    raw.raw.push("UniqueID", "{1}");
    let mut kept = Sheet::default();
    kept.passthrough.push(0, diacraft_doc::RawNode::Text(Arc::from("a node of a newer build")));
    let none: &[usize] = &[];
    assert!(equal_sheets(&plain, none, &Sheet::default(), none), "equal in everything");
    assert!(!equal_sheets(&plain, none, &raw, none), "a raw attribute tells them apart");
    assert!(!equal_sheets(&raw, none, &plain, none));
    assert!(!equal_sheets(&plain, none, &kept, none), "a kept node tells them apart");
    assert!(!equal_sheets(&kept, none, &plain, none));
    assert!(equal_sheets(&raw, none, &raw.clone(), none));
    assert!(equal_sheets(&kept, none, &kept.clone(), none));
    // And a different class of sections is another sheet.
    assert!(!equal_sheets(&plain, &[1], &Sheet::default(), &[2]));
    assert_eq!(sheet_key(&plain, none), sheet_key(&raw, none), "the key does not see them: the comparison does");
}

#[test]
fn sheets_are_told_apart_by_comparison_when_every_key_agrees() {
    let one = section("1");
    let two = section("2");
    let mut classes = Classifier::colliding();
    let (a, b, c) = (sheet_with(vec![Arc::clone(&one)]), sheet_with(vec![Arc::clone(&two)]), sheet_with(vec![section("1")]));
    for s in [&a, &b, &c] {
        classes.place(s);
    }
    let class = |s: &Arc<Sheet>| classes.by_addr[&Arc::as_ptr(s).addr()];
    assert_eq!(class(&a), class(&c), "equal sections, equal sheets");
    assert_ne!(class(&a), class(&b));
    let done = classes.finish();
    assert_eq!(done.held.values().copied().max(), Some(2));
}

/// The classes of the units that `own` and the shapes of `lists` hold, **each section counted at each place of its sheet**: the plain way, which [`Classifier`] has to say the same as.
fn place_by_place<'a>(mut met: Classifier<'a>, own: &'a Arc<Sheet>, lists: &[&'a ShapeList]) -> Classes {
    let mut counts: HashMap<usize, u32> = HashMap::new();
    let mut stack: Vec<&'a ShapeList> = lists.to_vec();
    let mut place = |s: &'a Arc<Sheet>| {
        *counts.entry(met.sheet(s)).or_insert(0) += 1;
        for section in &s.sections {
            *counts.entry(met.section(section)).or_insert(0) += 1;
        }
    };
    place(own);
    while let Some(list) = stack.pop() {
        for shape in list {
            place(&shape.sheet);
            if !shape.children.is_empty() {
                stack.push(&shape.children);
            }
        }
    }
    Classes {
        class: met.by_addr.into_iter().filter(|(addr, rep)| addr != rep).collect(),
        held: counts.into_iter().filter(|(_, places)| *places >= 2).collect(),
    }
}

/// The classes as [`Classifier`] finds them.
fn found<'a>(mut met: Classifier<'a>, own: &'a Arc<Sheet>, lists: &[&'a ShapeList]) -> Classes {
    met.place(own);
    met.shapes(lists);
    met.finish()
}

/// The groups of equal allocations of `sheets` and their sections, and the places of each group that two or more places hold, whichever allocation gave a group its name: a group is named by the
/// least of its addresses.
fn groups(classes: &Classes, sheets: &[Arc<Sheet>]) -> (HashMap<usize, usize>, HashMap<usize, u32>) {
    let addresses = || sheets.iter().flat_map(|s| std::iter::once(Arc::as_ptr(s).addr()).chain(s.sections.iter().map(|x| Arc::as_ptr(x).addr())));
    let class_of = |addr: usize| classes.class.get(&addr).copied().unwrap_or(addr);
    let mut least: HashMap<usize, usize> = HashMap::new();
    for addr in addresses() {
        let name = least.entry(class_of(addr)).or_insert(addr);
        *name = addr.min(*name);
    }
    let held = classes.held.iter().map(|(rep, places)| (least[rep], *places)).collect();
    (addresses().map(|addr| (addr, least[&class_of(addr)])).collect(), held)
}

/// Sheets that share sections, that are equal to others and that differ: a section is one of a few allocations, or an allocation of its own that may say what another says, and a sheet may hold
/// one twice.
fn random_sheets(numbers: &mut Numbers) -> Vec<Arc<Sheet>> {
    let shared: Vec<Arc<Section>> = (0..4).map(|i| section(&(i / 2).to_string())).collect();
    let mut sheets: Vec<Arc<Sheet>> = Vec::new();
    for _ in 0..12 {
        let of: Vec<Arc<Section>> = (0..numbers.below(5))
            .map(|_| match numbers.below(3) {
                0 => section(&numbers.below(3).to_string()),
                _ => Arc::clone(&shared[numbers.below(shared.len())]),
            })
            .collect();
        // Some are a second allocation of a sheet that is there already.
        let twin = (!sheets.is_empty() && numbers.below(3) == 0).then(|| Arc::new(Sheet::clone(&sheets[numbers.below(sheets.len())])));
        sheets.push(twin.unwrap_or_else(|| sheet_with(of)));
    }
    sheets
}

/// Shapes that hold `sheets` at places drawn at random, some in groups and groups of groups.
fn random_shapes(numbers: &mut Numbers, sheets: &[Arc<Sheet>], depth: usize) -> ShapeList {
    let shapes = (0..=numbers.below(12)).map(|i| {
        let mut shape = diacraft_doc::Shape::new(u32::try_from(i).unwrap() + 1);
        shape.sheet = Arc::clone(&sheets[numbers.below(sheets.len())]);
        if depth < 3 && numbers.below(4) == 0 {
            shape.children = random_shapes(numbers, sheets, depth + 1);
        }
        Arc::new(shape)
    });
    ShapeList::from_vec(shapes.collect())
}

/// **The file is written by the classes alone, so equal classes are equal bytes.** Random parts of sheets that many places hold, one place or none, of sections that different sheets share, and of
/// equal units in allocations of their own: the classes and the places of each are those of the plain way, also when every key agrees and the order of the places says which unit is entered.
#[test]
fn the_classes_and_their_places_are_those_of_a_count_of_each_section_at_each_place() {
    let mut numbers = Numbers(0x9e37_79b9_7f4a_7c15);
    let (mut shared_sheets, mut twins) = (0, 0);
    for part in 0..400 {
        let sheets = random_sheets(&mut numbers);
        // The sheet of the page itself is one that a shape may hold as well.
        let own = Arc::clone(&sheets[numbers.below(sheets.len())]);
        let shapes = random_shapes(&mut numbers, &sheets, 0);
        for collide in [false, true] {
            let new = || if collide { Classifier::colliding() } else { Classifier::new() };
            let (plain, got) = (place_by_place(new(), &own, &[&shapes]), found(new(), &own, &[&shapes]));
            assert_eq!(got.class, plain.class, "part {part}, every key the same: {collide}: the class of each unit");
            assert_eq!(got.held, plain.held, "part {part}, every key the same: {collide}: the places of each class");
            twins += plain.class.len();
        }
        shared_sheets += sheets.iter().filter(|s| Arc::strong_count(s) > 2).count();
    }
    assert!(shared_sheets > 400 && twins > 400, "the parts share: {shared_sheets} sheets in more than one place, {twins} equal units");
}

/// The first unit of a class gives it its name, so the order of the places changes the names. It changes nothing else: the same units are equal, in as many places.
#[test]
fn whichever_place_comes_first_the_same_units_are_equal_and_have_the_same_places() {
    let mut numbers = Numbers(0x2545_f491_4f6c_dd1d);
    for part in 0..200 {
        let sheets = random_sheets(&mut numbers);
        let own = Arc::clone(&sheets[0]);
        // Every sheet has a place, so that each is met in every order.
        let mut placed: Vec<Arc<diacraft_doc::Shape>> = (0..30usize)
            .map(|i| {
                let mut shape = diacraft_doc::Shape::new(u32::try_from(i).unwrap() + 1);
                shape.sheet = Arc::clone(&sheets[if i < sheets.len() { i } else { numbers.below(sheets.len()) }]);
                Arc::new(shape)
            })
            .collect();
        let in_order = ShapeList::from_vec(placed.clone());
        let want = groups(&found(Classifier::new(), &own, &[&in_order]), &sheets);
        for _ in 0..3 {
            for i in (1..placed.len()).rev() {
                placed.swap(i, numbers.below(i + 1));
            }
            let shuffled = ShapeList::from_vec(placed.clone());
            assert_eq!(groups(&found(Classifier::new(), &own, &[&shuffled]), &sheets), want, "part {part}");
        }
    }
}

/// A sheet that a thousand shapes hold costs what it costs in one.
#[test]
fn the_sections_of_a_sheet_are_looked_at_as_often_for_one_shape_as_for_a_thousand() {
    let own = sheet_with(Vec::new());
    let one = sheet_with((0..100).map(|i| section(&i.to_string())).collect());
    let looks = |shapes: u32| {
        let held = ShapeList::from_vec(
            (1..=shapes)
                .map(|id| {
                    let mut shape = diacraft_doc::Shape::new(id);
                    shape.sheet = Arc::clone(&one);
                    Arc::new(shape)
                })
                .collect(),
        );
        let before = super::seams::sections_looked_at();
        let classes = found(Classifier::new(), &own, &[&held]);
        assert_eq!(classes.held.get(&Arc::as_ptr(&one).addr()).copied(), (shapes > 1).then_some(shapes), "the places of the sheet");
        super::seams::sections_looked_at() - before
    };
    let (in_one, in_a_thousand) = (looks(1), looks(1_000));
    assert_eq!(in_one, in_a_thousand, "sections looked at for one shape and for a thousand");
    assert!(in_one <= 200, "{in_one} looks at a hundred sections");
}
