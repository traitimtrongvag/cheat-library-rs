// ============================================================================
// Offsets template
// ============================================================================
//
// Use this file to store game-specific offsets.
//
// How to use:
//   1. Fill in the entries below (or duplicate the module structure for
//      another game/version).
//   2. Method offsets (Rva):
//        - Store the method's RVA relative to the ELF load base as a hex string.
//        - RVA = method address in the binary - ELF load base address.
//        - Leave the string empty ("") when the method should be resolved by
//          name at runtime instead of by address.
//   3. Field offsets (Field):
//        - Store the object-relative field offset as a `usize` (typically hex).
//        - These come from the IL2CPP dump (dump.cs) of the target version.
//   4. Uncomment the entries you need and replace the example values.
//
#[allow(non_snake_case)]
pub mod SS {
    #[allow(non_upper_case_globals)]
    pub mod Rva {
        // pub const ExampleOffset: &str = "0x123456"; // method RVA
    }

    #[allow(non_upper_case_globals)]
    pub mod Field {
        // pub const ExampleField: usize = 0x1a; // field offset
    }
}
