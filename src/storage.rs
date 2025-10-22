use core::ops::Range;

use common::Station;
use embedded_storage_async::nor_flash::NorFlash;
use sequential_storage::{
    cache::NoCache,
    map::{Key, SerializationError, Value},
};

pub const INFO_START_ADDR: u32 = 0x0;

#[derive(Debug, Clone)]
pub struct Info {
    pub station: Station,
    pub last_update_ts: u64,
}

impl Info {
    fn try_from_stored(stored: &StoredInfo) -> Option<Self> {
        let station = Station::try_from(stored.station).ok()?;
        Some(Self {
            station,
            last_update_ts: stored.last_update_ts,
        })
    }
}

impl Default for Info {
	fn default() -> Self {
		Self {
			station: Station::SF22ndStreet,
			last_update_ts: 0,
		}
	}
}

#[derive(Debug, Clone)]
struct StoredInfo {
    station: u8,
    last_update_ts: u64,
}

impl StoredInfo {
    pub const SER_SIZE: usize = size_of::<u8>() + size_of::<u64>();
}

impl<'a> Value<'a> for StoredInfo {
    fn serialize_into(&self, buffer: &mut [u8]) -> Result<usize, SerializationError> {
        if buffer.len() < Self::SER_SIZE {
            return Err(SerializationError::BufferTooSmall);
        }
        buffer[0] = self.station;
        buffer[1..size_of::<u64>()].copy_from_slice(&self.last_update_ts.to_le_bytes());
        Ok(Self::SER_SIZE)
    }

    fn deserialize_from(buffer: &'a [u8]) -> Result<Self, SerializationError>
    where
        Self: Sized,
    {
        if buffer.len() < Self::SER_SIZE {
            Err(SerializationError::BufferTooSmall)
        } else {
            let station = buffer[0];
            let last_update_ts =
                u64::from_le_bytes((&buffer[1..size_of::<u64>()]).try_into().unwrap());
            Ok(Self {
                station,
                last_update_ts,
            })
        }
    }
}

const fn flash_range<S: NorFlash>() -> Range<u32> {
    0..2 * S::ERASE_SIZE as u32
}

pub async fn store_info<S: NorFlash>(
    storage: &mut S,
    station: Station,
    last_update_ts: u64,
) -> Result<(), sequential_storage::Error<S::Error>> {
    sequential_storage::erase_all(storage, flash_range::<S>()).await?;
    let mut buffer = [0; StoredInfo::SER_SIZE.next_multiple_of(32)];
    let value = StoredInfo {
        station: station as u8,
        last_update_ts,
    };
    sequential_storage::map::store_item(
        storage,
        flash_range::<S>(),
        &mut NoCache::new(),
        &mut buffer,
        &(),
        &value,
    )
    .await?;
    Ok(())
}

pub async fn load_info<S: NorFlash>(storage: &mut S) -> Option<Info> {
    let mut buffer = [0; StoredInfo::SER_SIZE.next_multiple_of(32)];
    let mut cache = NoCache::new();
    let mut iter = sequential_storage::map::fetch_all_items::<(), _, _>(
        storage,
        flash_range::<S>(),
        &mut cache,
        &mut buffer,
    )
    .await
    .ok()?;

    let mut curr_info = None;
    while let Some((_, value)) = iter.next::<StoredInfo>(&mut buffer).await.ok()? {
        curr_info = Some(value);
    }

    curr_info.as_ref().and_then(Info::try_from_stored)
}
