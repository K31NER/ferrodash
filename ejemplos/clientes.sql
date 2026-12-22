-- Datos de ejemplo para probar ferrodash.
-- Se puede ejecutar las veces que quieras: borra la tabla y la vuelve a crear.

SET client_encoding TO 'UTF8';  -- para que las tildes se lean bien en Windows

DROP TABLE IF EXISTS cliente;

CREATE TABLE cliente (
    id     integer GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    nombre text    NOT NULL,
    edad   integer NOT NULL,
    sueldo numeric(12, 2)  -- admite NULL a propósito: en Rust llega como Option
);

INSERT INTO cliente (nombre, edad, sueldo) VALUES
    ('Ana Gómez',        22, 1450000),
    ('Jorge Díaz',       25, 1800000),
    ('Laura Restrepo',   28, 2600000),
    ('Carlos Mejía',     31, NULL),
    ('Valentina Ruiz',   34, 3900000),
    ('Andrés Cárdenas',  38, 4300000),
    ('Paola Herrera',    42, 5200000),
    ('Miguel Torres',    47, 4950000),
    ('Sofía Londoño',    53, NULL),
    ('Hernán Castaño',   60, 6100000);
