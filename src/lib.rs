use pgrx::prelude::*;

::pgrx::pg_module_magic!(name, version);

// Funciones de la extension

// funcion de prueba
#[pg_extern]
fn hello_ferrodash() -> &'static str {
    "Hello, ferrodash"
}

// Funciones 


// Funcion para contar registros
#[pg_extern]
fn contar_registros(table_name: &str) -> Result<
    TableIterator<'static,(
    name!(tabla, String), 
    name!(registros, Option<i64>)
    )>, 
    spi::Error> {

    let tabla = spi::quote_identifier(table_name);
    let consulta = format!("SELECT count(*) FROM {tabla}");
    let total: Option<i64> = Spi::get_one(&consulta)?;

    Ok(TableIterator::once((table_name.to_string(), total)))
}

#[cfg(any(test, feature = "pg_test"))]
#[pg_schema]
mod tests {
    use pgrx::prelude::*;

    #[pg_test]
    fn test_hello_ferrodash() {
        assert_eq!("Hello, ferrodash", crate::hello_ferrodash());
    }

}

#[cfg(feature = "pg_bench")]
#[pg_schema]
mod benches {
    use pgrx::prelude::*;
    use pgrx_bench::{Bencher, black_box};

    #[pg_bench]
    fn bench_hello_ferrodash(b: &mut Bencher) {
        b.iter(|| {
            black_box(crate::hello_ferrodash());
        });
    }
}

/// This module is required by `cargo pgrx test` invocations.
/// It must be visible at the root of your extension crate.
#[cfg(test)]
pub mod pg_test {
    pub fn setup(_options: Vec<&str>) {
        // perform one-off initialization when the pg_test framework starts
    }

    #[must_use]
    pub fn postgresql_conf_options() -> Vec<&'static str> {
        // return any postgresql.conf settings that are required for your tests
        vec![]
    }
}
