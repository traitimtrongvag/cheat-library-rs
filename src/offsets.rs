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
//        - Store the method's RVA relative to the ELF load base as a numeric
//          value and decode it with `obfnum!` when initializing:
//              let method_rva = obfnum!(usize, 0x123456);
//        - RVA = method address in the binary - ELF load base address.
//        - Keep a name-resolved method separate from its numeric RVA.
//   3. Field offsets (Field):
//        - Decode object-relative field offsets at initialization in the same
//          way:
//              let field_offset = obfnum!(usize, 0x1a);
//        - These come from the IL2CPP dump (dump.cs) of the target version.
//   4. Import `obfnum` from `crate::includes::tools::obfuscation` in the
//      initialization module, then replace the example values with the target
//      version's offsets.
//

#[allow(non_snake_case)]
pub mod SS {
    #[allow(non_upper_case_globals)]
    pub mod Rva {
        // let get_health = obfnum!(usize, 0x123456); // Player.GetHealth RVA
        // let set_position = obfnum!(usize, 0x654321); // Transform.SetPosition RVA
    }

    #[allow(non_upper_case_globals)]
    pub mod Field {
        // let player_health = obfnum!(usize, 0x1A8); // Player.health field offset
        // let transform_position = obfnum!(usize, 0x90); // Transform.position field offset
    }
}
