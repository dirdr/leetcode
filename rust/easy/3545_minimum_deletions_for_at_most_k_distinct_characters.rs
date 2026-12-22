impl Solution {
    pub fn min_deletion(s: String, k: i32) -> i32 {
        let mut freqs = vec![0; 26];
        for ch in s.chars() {
            freqs[(ch as u8- b'a') as usize] += 1;
        }
        freqs.sort_unstable();
        let mut answer = 0;
        let uniques = freqs.into_iter()
            .skip_while(|&x| x == 0)
            .collect::<Vec<_>>();
        let mut n = uniques.len();
        for &cnt in &uniques {
            if n <= k as usize {
                break;
            }
            answer += cnt;
            n -= 1;
        }
        answer
    }
}
