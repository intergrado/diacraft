//! The walk upward over tables of holders, without a drawing.

use super::{MAX_STEPS, walk_up};

const SHAPES: usize = 4;

/// The walk from the shape 0 over a table that gives the shapes each is held by.
fn walked(table: &[Vec<u32>]) -> Vec<u32> {
    walk_up(0, |shape, place| Ok::<_, ()>(table[shape as usize].get(place).copied())).unwrap()
}

/// Every table of four shapes, each held by any of the four, itself among them: 65,536 tables. The proof beside the walk goes over three shapes with two holders each.
#[test]
fn every_table_of_four_shapes_gives_each_shape_before_its_holders_or_nothing_for_a_ring() {
    let mut rings = 0;
    for number in 0_u32..1 << (SHAPES * SHAPES) {
        let is_held = |shape: usize, holder: usize| number >> (SHAPES * shape + holder) & 1 == 1;
        let table: Vec<Vec<u32>> = (0..SHAPES).map(|shape| (0..4).filter(|holder| is_held(shape, *holder as usize)).collect()).collect();
        let mut above = [[false; SHAPES]; SHAPES];
        for (shape, holders) in above.iter_mut().enumerate() {
            for (holder, is_above) in holders.iter_mut().enumerate() {
                *is_above = is_held(shape, holder);
            }
        }
        for by in 0..SHAPES {
            for shape in 0..SHAPES {
                for holder in 0..SHAPES {
                    above[shape][holder] |= above[shape][by] && above[by][holder];
                }
            }
        }
        let met: Vec<usize> = (0..SHAPES).filter(|shape| *shape == 0 || above[0][*shape]).collect();
        let order = walked(&table);
        if met.iter().any(|shape| above[*shape][*shape]) {
            assert_eq!(order, [0; 0], "{table:?}");
            rings += 1;
            continue;
        }
        let place = |shape: usize| order.iter().position(|walked| *walked as usize == shape);
        assert_eq!((order.len(), place(0)), (met.len(), Some(0)), "{table:?}: {order:?}");
        for shape in met {
            let own = place(shape).unwrap();
            assert!(table[shape].iter().all(|holder| place(*holder as usize).unwrap() > own), "{table:?}: {order:?}");
        }
    }
    assert!(rings > 0 && rings < 1 << (SHAPES * SHAPES));
}

#[test]
fn a_chain_is_walked_up_to_the_most_steps_and_a_longer_one_counts_as_none() {
    let chain = |above: usize| -> Vec<Vec<u32>> {
        let mut table: Vec<Vec<u32>> = (1..=above).map(|holder| vec![u32::try_from(holder).unwrap()]).collect();
        table.push(Vec::new());
        table
    };
    assert_eq!(walked(&chain(MAX_STEPS)).len(), MAX_STEPS + 1);
    assert_eq!(walked(&chain(MAX_STEPS + 1)), [0; 0]);
}
