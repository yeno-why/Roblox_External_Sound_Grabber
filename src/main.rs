include!(concat!(env!("OUT_DIR"), "/asm_blobs.rs"));
use pymem::{Pymem, protection, allocation};
use std::mem::offset_of;

mod offsets;

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct shared_memory {
    pub enabled: bool,
    pub play: usize,
    pub state: u32,
    pub sound: usize,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {

    let pm: Pymem = Pymem::open_process_from_name("RobloxPlayerBeta.exe")?;
   
    let base: usize = pm.base_address()?;
    println!("base: {:#X}", base);

    let shlwapi = pm.module("shlwapi.dll")?; // the goat
    println!("shlwapi: {:#X}", shlwapi.base);

    let sm: shared_memory = shared_memory {
        enabled: true,
        play: pm.read_ptr(base + offsets::SOUND_PLAY)?,
        state: 1,
        sound: 0
    };

    let bytes: &[u8] = unsafe{ std::slice::from_raw_parts(&sm as *const shared_memory as *const u8, std::mem::size_of::<shared_memory>()) };
    let sm_addr = pm.allocate_ex(bytes.len(), allocation::MEM_COMMIT | allocation::MEM_RESERVE, protection::PAGE_READWRITE)?;
    pm.write_bytes(sm_addr, bytes)?;

    println!("shared memory: {:#?}", &sm);

    let mut shell: Vec<u8> = ASM_SOUND.to_vec();
    if let Some(pos) = shell.windows(8).position(|w: &[u8]| w == 0x1151721933u64.to_le_bytes()) {
        shell[pos..pos + 8].copy_from_slice(&(sm_addr as u64).to_le_bytes());
    }

    pm.suspend_thread(pm.main_thread_id()?)?;
    pm.with_protection(shlwapi.base + 0x1000, shell.len(), protection::PAGE_EXECUTE_READWRITE, |_| {
        return pm.write_bytes(shlwapi.base + 0x1000, &shell);
    })?;
    pm.resume_thread(pm.main_thread_id()?)?;

    println!("shell: {:#X}", shlwapi.base + 0x1000);

    pm.write_ptr(base + offsets::SOUND_PLAY, shlwapi.base + 0x1000)?;

    unsafe {
        loop {
            let state: u32 = pm.read::<u32>(sm_addr + offset_of!(shared_memory, state))?;
            if state == 3 {
                let sound: usize = pm.read::<usize>(sm_addr + offset_of!(shared_memory, sound))?;
               // println!("sound: {:#X}", sound);
                println!("{}", pm.read_string(pm.read::<usize>(sound + 0xb0)?, 256)?.trim_start_matches("rbxassetid://"));
                pm.write::<u32>(sm_addr + offset_of!(shared_memory, state), 1)?;
            }
        }
    }
}