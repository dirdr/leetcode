use std::collections::HashMap;

impl Solution {
    pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
        let mut map = HashMap::new();
        for &b in &bulbs {
            *map.entry(b).or_insert(0) += 1;
        }
        let mut on = map.into_iter()
        .filter(|&(_, v)| v % 2 != 0)
        .map(|(k, _)| k)
        .collect::<Vec<_>>();
        on.sort_unstable();
        on
    }
}
