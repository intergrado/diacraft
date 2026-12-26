//! **The deepest nesting a drawing may have is read, and written back, on a small stack** ([`diacraft_testkit_base::stack`]).

use diacraft_testkit::package::{PageSpec, VsdxBuilder, nested_shapes, shape};
use diacraft_testkit_base::stack::on_small_stack;
use diacraft_vsdx::{Limits, OriginalBytes, read, write};

/// The deepest nesting the default limits read: the XML of a page may be 200 elements deep, and a shape at level `d` stands at depth `2d + 1`.
const DEPTH: usize = 99;

#[test]
fn the_deepest_groups_are_read_and_written_on_a_small_stack() {
    let bytes = VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&nested_shapes(DEPTH - 1, &shape(9999, "")))).build();
    on_small_stack(|| {
        let (doc, report) = read(&bytes, &Limits::default()).unwrap();
        assert_eq!(report.stats.max_shape_depth, DEPTH);
        let from_model = write(&doc, None).unwrap();
        let into_the_file = write(&doc, Some(&OriginalBytes { bytes: &bytes, baseline: Some(&doc) })).unwrap();
        for file in [from_model, into_the_file] {
            assert_eq!(read(&file, &Limits::default()).unwrap().1.stats.max_shape_depth, DEPTH);
        }
    });
}
