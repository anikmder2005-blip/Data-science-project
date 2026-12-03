    impl Solution {
    pub fn sort_items(n: i32, m: i32, group: Vec<i32>, before_items: Vec<Vec<i32>>) -> Vec<i32> {
		let (mut n, m) = (n as usize, m as usize);
		let mut ans: Vec<i32> = vec![];
		let mut graph: Vec<Vec<usize>> = vec![vec![]; n];
		let mut node_indegree: Vec<i32> = vec![0; n];
		let mut group_indegree: Vec<i32> = vec![0; m + 1];
		let group: Vec<usize> = group.into_iter().map(|x| (x + 1) as usize).collect(); 
		let mut group_c: Vec<i32> = vec![0; m + 1];

		for (ch, parents) in before_items.iter().enumerate() {
			for &par in parents.iter() {
				graph[par as usize].push(ch);
				node_indegree[ch] += 1;
				if group[par as usize] == 0 || group[ch] == 0 || group[ch] == group[par as usize] { continue;}
				group_indegree[group[ch]] += 1;
			}
		}

		let mut group_que: Vec<usize> = vec![];
		let mut node_que: Vec<Vec<usize>> = vec![vec![]; m + 1];
		

		for node in 0..n {
			if group[node] != 0 { group_c[group[node]] += 1;}
			if node_indegree[node] == 0 {
				node_que[group[node]].push(node);
			}
		}

		for (group, &c) in group_indegree.iter().enumerate().skip(1) {
			if group_c[group] > 0 && c == 0 {
				group_que.push(group);
			}
		}

		loop {
			let mut new_n = n;
			while let Some(node) = node_que[0].pop() {
				new_n -= 1;
				ans.push(node as i32);
				for &ch in graph[node].iter() {
					node_indegree[ch] -= 1;
					if node_indegree[ch] == 0 { node_que[group[ch]].push(ch);}

				}
			}
			if let Some(gr) = group_que.pop() {
				let mut gr_c = group_c[gr];
				while let Some(par) = node_que[gr].pop() {
					gr_c -= 1;
					new_n -= 1;

					ans.push(par as i32);
					for &ch in graph[par].iter() {
						node_indegree[ch] -= 1;
						if node_indegree[ch] == 0 { node_que[group[ch]].push(ch);}
						if group[ch] == 0 || group[ch] == group[par] { continue; }
						group_indegree[group[ch]] -= 1;
						if group_indegree[group[ch]] == 0 { group_que.push(group[ch]);}
						
					}
				}
				if gr_c > 0 { return vec![];}
			}

			if new_n == n { break;}
			n = new_n;
		}

		if n > 0 { return vec![];}
		ans
    }
}