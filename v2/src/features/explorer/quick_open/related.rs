pub struct Related {
    pub file: &'static str,
    pub imports: &'static [&'static str],
    pub used_by: &'static [&'static str],
    pub tests: &'static [&'static str],
}

pub const RELATED: [Related; 6] = [
    Related {
        file: "src/todos.ts",
        imports: &["src/storage.ts"],
        used_by: &["src/ui/item.ts", "src/ui/list.ts"],
        tests: &["test/todos.test.ts"],
    },
    Related {
        file: "src/storage.ts",
        imports: &["src/todos.ts"],
        used_by: &["src/todos.ts"],
        tests: &[],
    },
    Related { file: "src/main.ts", imports: &["src/ui/list.ts"], used_by: &[], tests: &[] },
    Related {
        file: "src/ui/item.ts",
        imports: &["src/todos.ts"],
        used_by: &["src/ui/list.ts"],
        tests: &[],
    },
    Related {
        file: "src/ui/list.ts",
        imports: &["src/todos.ts", "src/ui/item.ts"],
        used_by: &["src/main.ts"],
        tests: &[],
    },
    Related { file: "test/todos.test.ts", imports: &["src/todos.ts"], used_by: &[], tests: &[] },
];
