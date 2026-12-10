use super::GvisorError;

const ELF_HEADER: usize = 64;
const PROGRAM_HEADER: usize = 56;

pub(super) fn validate(elf: &[u8]) -> Result<(), GvisorError> {
    let invalid = || GvisorError::InvalidArtifact("expected a static Linux AMD64 ELF executable");
    let header = elf.get(..ELF_HEADER).ok_or_else(invalid)?;
    if header[..7] != *b"\x7fELF\x02\x01\x01"
        || !matches!(header[7], 0 | 3)
        || u16_at(header, 16) != 2 // ET_EXEC
        || u16_at(header, 18) != 62 // EM_X86_64
        || u32_at(header, 20) != 1
        || u16_at(header, 52) != ELF_HEADER as u16
        || u16_at(header, 54) != PROGRAM_HEADER as u16
    {
        return Err(invalid());
    }

    let entry = u64_at(header, 24);
    let offset = usize::try_from(u64_at(header, 32)).map_err(|_| invalid())?;
    let count = usize::from(u16_at(header, 56));
    if count == 0 || count > 128 || offset < ELF_HEADER {
        return Err(invalid());
    }
    let end = offset
        .checked_add(count * PROGRAM_HEADER)
        .ok_or_else(invalid)?;
    let table = elf.get(offset..end).ok_or_else(invalid)?;
    let mut executable_entry = false;
    for program in table.as_chunks::<PROGRAM_HEADER>().0 {
        match u32_at(program, 0) {
            2 | 3 => return Err(invalid()), // PT_DYNAMIC or PT_INTERP
            1 => {
                let file_offset = u64_at(program, 8);
                let address = u64_at(program, 16);
                let file_len = u64_at(program, 32);
                let mem_len = u64_at(program, 40);
                if file_len > mem_len
                    || file_offset
                        .checked_add(file_len)
                        .is_none_or(|end| end > elf.len() as u64)
                    || address.checked_add(mem_len).is_none()
                {
                    return Err(invalid());
                }
                if u32_at(program, 4) & 1 != 0 {
                    executable_entry |= entry
                        .checked_sub(address)
                        .is_some_and(|offset| offset < file_len);
                }
            }
            _ => {}
        }
    }
    if !executable_entry {
        return Err(invalid());
    }
    Ok(())
}

fn u16_at(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes(bytes[offset..offset + 2].try_into().unwrap())
}

fn u32_at(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

fn u64_at(bytes: &[u8], offset: usize) -> u64 {
    u64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap())
}
