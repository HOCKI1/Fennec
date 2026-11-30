use std::sync::RwLock;

/// 64-way partitioned write watch journal and locks.
/// Prevents global lock contention between 8 worker threads and the main submission thread.
pub struct PartitionedJournal<T> {
    partitions: Vec<RwLock<T>>,
    num_partitions: usize,
}

impl<T: Default> PartitionedJournal<T> {
    pub fn new(num_partitions: usize) -> Self {
        let mut partitions = Vec::with_capacity(num_partitions);
        for _ in 0..num_partitions {
            partitions.push(RwLock::new(T::default()));
        }
        Self {
            partitions,
            num_partitions,
        }
    }

    #[inline]
    pub fn partition_for_address(&self, address: u64) -> &RwLock<T> {
        // Hash / slice address by 64 KiB page boundaries
        let page_idx = (address >> 16) as usize;
        let p_idx = page_idx % self.num_partitions;
        &self.partitions[p_idx]
    }

    pub fn for_each_partition<F: FnMut(&mut T)>(&self, mut f: F) {
        for p in &self.partitions {
            let mut guard = p.write().unwrap();
            f(&mut *guard);
        }
    }
}
