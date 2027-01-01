//! The scripts of the specification's test vectors, which the fuzz targets start from and the crate's tests read.

/// A table with a primary key and two other columns.
pub const V1: &str = r#"CREATE TABLE author (id INTEGER PRIMARY KEY, name VARCHAR(80) NOT NULL, born DATE);
"#;

/// The parent of a foreign key stands after its child.
pub const V2: &str = r#"CREATE TABLE publisher (id INTEGER PRIMARY KEY, name TEXT);
CREATE TABLE book (
  isbn CHAR(13) PRIMARY KEY,
  title TEXT NOT NULL,
  publisher_id INTEGER NOT NULL REFERENCES publisher (id),
  editor_id INTEGER REFERENCES person
);
CREATE TABLE person (id INTEGER PRIMARY KEY, name TEXT);
"#;

/// A table that joins two others.
pub const V3: &str = r#"CREATE TABLE orders (id INT PRIMARY KEY);
CREATE TABLE product (id INT PRIMARY KEY);
CREATE TABLE order_item (
  quantity INT NOT NULL,
  order_id INT REFERENCES orders ON DELETE CASCADE,
  product_id INT NOT NULL,
  PRIMARY KEY (order_id, product_id),
  CONSTRAINT item_product FOREIGN KEY (product_id) REFERENCES product (id) ON UPDATE NO ACTION
);
"#;

/// One to one: a shared primary key, and a unique column.
pub const V4: &str = r#"CREATE TABLE person (id INT PRIMARY KEY);
CREATE TABLE passport (person_id INT PRIMARY KEY REFERENCES person (id), number CHAR(9) NOT NULL UNIQUE);
CREATE TABLE desk (id INT PRIMARY KEY, person_id INT UNIQUE REFERENCES person (id));
"#;

/// A key of two columns, one of which may hold NULL.
pub const V5: &str = r#"CREATE TABLE room (building INT, number INT, PRIMARY KEY (building, number));
CREATE TABLE booking (id INT PRIMARY KEY, building INT NOT NULL, number INT,
  FOREIGN KEY (building, number) REFERENCES room);
CREATE TABLE repair (id INT PRIMARY KEY, building INT NOT NULL, number INT,
  FOREIGN KEY (building, number) REFERENCES room MATCH FULL);
CREATE TABLE lock_code (building INT UNIQUE, number INT, code TEXT,
  FOREIGN KEY (building, number) REFERENCES room (building, number));
"#;

/// A table that refers to itself, and two keys between the same two tables.
pub const V6: &str = r#"CREATE TABLE node (id INT PRIMARY KEY, parent_id INT REFERENCES node);
CREATE TABLE link (from_id INT NOT NULL REFERENCES node, to_id INT NOT NULL REFERENCES node,
  FOREIGN KEY (to_id) REFERENCES node (id));
"#;

/// The shape of a PostgreSQL dump.
pub const V7: &str = r#"\restrict k3
SET client_encoding = 'UTF8';
CREATE FUNCTION public.touch() RETURNS trigger LANGUAGE plpgsql AS $_$
BEGIN
  CREATE TABLE inner_one (id integer);
  RETURN NEW;
END; $_$;
CREATE TABLE public.city (
    id integer NOT NULL,
    name character varying(60) DEFAULT 'it''s; new'::character varying NOT NULL,
    seen timestamp(3) with time zone
);
ALTER TABLE public.city OWNER TO app;
CREATE TABLE public.street (id bigint NOT NULL, city_id integer, tags text[]);
COPY public.city (id, name, seen) FROM stdin;
1	St John's; CREATE TABLE fake (x int);	\N
\.
ALTER TABLE ONLY public.city
    ADD CONSTRAINT city_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.street
    ADD CONSTRAINT street_city_fk FOREIGN KEY (city_id) REFERENCES public.city(id) ON DELETE SET NULL;
COMMENT ON TABLE public.city IS 'A town or city';
COMMENT ON COLUMN public.city.seen IS 'Last visit';
\unrestrict k3
"#;

/// The shape of a MySQL or MariaDB dump.
pub const V8: &str = r#"/*!40101 SET NAMES utf8mb4 */;
DROP TABLE IF EXISTS `team`;
CREATE TABLE `team` (
  `id` int(10) unsigned NOT NULL AUTO_INCREMENT,
  `name` varchar(40) NOT NULL DEFAULT '' COMMENT 'Shown; on the shirt',
  `made` timestamp /*!50601 NOT NULL */ DEFAULT current_timestamp() ON UPDATE current_timestamp(),
  PRIMARY KEY (`id`),
  UNIQUE KEY `team_name` (`name`(20)),
  KEY `made` (`made`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COMMENT='Teams of the league';
INSERT INTO `team` VALUES (1,'O\'Hara; Sons','2026-01-01'),(2,'); CREATE TABLE x (','2026-01-02');
# a comment; with a mark
CREATE TABLE `player` (
  `id` int(10) unsigned NOT NULL,
  `team_id` int(10) unsigned DEFAULT NULL,
  `kind` enum('a,b','c)') NOT NULL,
  PRIMARY KEY (`id`),
  CONSTRAINT `player_team` FOREIGN KEY (`team_id`) REFERENCES `team` (`id`) ON DELETE SET NULL
) ENGINE=InnoDB;
DELIMITER ;;
CREATE TRIGGER t1 BEFORE INSERT ON player FOR EACH ROW BEGIN
  CREATE TABLE y (z int);
END ;;
DELIMITER ;
"#;

/// The shape of a SQL Server script.
pub const V9: &str = r#"SET QUOTED_IDENTIFIER ON
GO
CREATE TABLE [dbo].[Order Line](
    [Id] [int] IDENTITY(1,1) NOT NULL,
    [Order] [int] NOT NULL,
    [Note]]s] [nvarchar](max) NULL,
    [Total]  AS ([Id]*(2)) PERSISTED,
 CONSTRAINT [PK_Line] PRIMARY KEY CLUSTERED ([Id] ASC) WITH (PAD_INDEX = OFF) ON [PRIMARY]
) ON [PRIMARY]
GO
CREATE TABLE [dbo].[Order]([Id] [int] NOT NULL PRIMARY KEY, [Placed] [datetime2](7) NOT NULL)
GO
ALTER TABLE [dbo].[Order Line] ADD CONSTRAINT [DF_Order] DEFAULT ((0)) FOR [Order]
GO
ALTER TABLE [dbo].[Order Line]  WITH CHECK ADD  CONSTRAINT [FK_Line_Order] FOREIGN KEY([Order])
REFERENCES [dbo].[Order] ([Id])
GO
ALTER TABLE [dbo].[Order Line] CHECK CONSTRAINT [FK_Line_Order]
GO
EXEC sys.sp_addextendedproperty @name=N'MS_Description', @value=N'One line; of an order',
    @level0type=N'SCHEMA', @level0name=N'dbo', @level1type=N'TABLE', @level1name=N'Order Line'
GO
"#;

/// SQL Server statements with no mark between them.
pub const V10: &str = r#"CREATE TABLE a (id int PRIMARY KEY)
CREATE TABLE b (id int PRIMARY KEY, a_id int NOT NULL)
ALTER TABLE b
ALTER COLUMN a_id bigint NULL
ALTER TABLE b ADD FOREIGN KEY (a_id) REFERENCES a
"#;

/// An Oracle script.
pub const V11: &str = r#"CREATE TABLE dept (deptno NUMBER(2) CONSTRAINT dept_pk PRIMARY KEY, dname VARCHAR2(14 CHAR) DEFAULT q'[it's; new]' NOT NULL);
CREATE GLOBAL TEMPORARY TABLE work_list (id NUMBER) ON COMMIT DELETE ROWS;
CREATE TABLE emp (empno NUMBER(4) NOT NULL, mgr NUMBER(4), deptno CONSTRAINT emp_dept REFERENCES dept);
CREATE OR REPLACE TRIGGER emp_t BEFORE INSERT ON emp FOR EACH ROW
BEGIN
  IF :new.mgr IS NULL THEN :new.mgr := 1; END IF;
END;
/
ALTER TABLE emp ADD (CONSTRAINT emp_pk PRIMARY KEY (empno), CONSTRAINT emp_mgr FOREIGN KEY (mgr) REFERENCES emp);
COMMENT ON COLUMN emp.mgr IS 'The manager';
"#;

/// An SQLite script.
pub const V12: &str = r#"PRAGMA foreign_keys=OFF;
.mode list
BEGIN TRANSACTION;
CREATE TABLE setting (key TEXT PRIMARY KEY, value, "check" INT) WITHOUT ROWID;
CREATE TABLE log (id INTEGER PRIMARY KEY AUTOINCREMENT, key varchar(10) REFERENCES setting);
INSERT INTO setting VALUES('path','C:\',1);
CREATE TRIGGER t AFTER INSERT ON log BEGIN
  UPDATE setting SET value = CASE WHEN 1 THEN 2 ELSE 3 END;
  DELETE FROM log;
END;
CREATE TABLE last (x);
COMMIT;
"#;

/// Quoted names, and names that differ in letter case.
pub const V13: &str = r#"CREATE TABLE "a ""b""" ("Id" INT PRIMARY KEY);
CREATE TABLE Item (ID INT PRIMARY KEY, other INT REFERENCES "a ""b""" ("Id"));
CREATE TABLE part (item_id INT NOT NULL REFERENCES ITEM (id));
CREATE TABLE "Twin" (id INT PRIMARY KEY);
CREATE TABLE "twin" (id INT PRIMARY KEY);
CREATE TABLE uses (t1 INT REFERENCES "twin", t2 INT REFERENCES TWIN);
"#;

/// Tables of several schemas.
pub const V14: &str = r#"CREATE TABLE sales.account (id INT PRIMARY KEY);
CREATE TABLE hr . account (id INT PRIMARY KEY);
CREATE TABLE hr.badge (account_id INT NOT NULL REFERENCES account);
CREATE TABLE audit (account_id INT REFERENCES account, badge INT REFERENCES badge);
"#;

/// Tables and columns made twice, and a table dropped.
pub const V15: &str = r#"CREATE TABLE IF NOT EXISTS a (id INT PRIMARY KEY, x INT, x TEXT);
CREATE TABLE IF NOT EXISTS a (id INT, y INT);
CREATE TABLE old (id INT PRIMARY KEY, a_id INT REFERENCES a);
DROP TABLE old;
CREATE OR REPLACE TABLE a (id INT PRIMARY KEY, z INT);
"#;

/// Mistakes in lists.
pub const V16: &str = r#"CREATE TABLE one (id INT PRIMARY KEY, , name TEXT);
CREATE TABLE (id INT);
CREATE TABLE two (
  id INT PRIMARY KEY,
  one_id INT REFERENCES one
CREATE TABLE three (id INT PRIMARY KEY, one_id INT, PRIMARY KEY (one_id), UNIQUE (nope));
CREAT TABLE four (id INT);
"#;

/// Parents that are not there or do not fit.
pub const V17: &str = r#"CREATE TABLE base (a INT, b INT, PRIMARY KEY (a, b));
CREATE TABLE c1 (x INT REFERENCES missing (id));
CREATE TABLE c2 (x INT NOT NULL REFERENCES base);
CREATE TABLE c3 (x INT NOT NULL REFERENCES base (nope));
CREATE TABLE c4 (x INT, FOREIGN KEY (y) REFERENCES base (a));
"#;

/// Tables that are not lists of columns.
pub const V18: &str = r#"CREATE TEMP TABLE scratch (id INT);
CREATE TABLE copy_of AS SELECT * FROM base;
CREATE TABLE like_it (LIKE base INCLUDING ALL, extra INT);
CREATE TABLE part_1 PARTITION OF base FOR VALUES FROM (1) TO (10);
CREATE TABLE son (own INT) INHERITS (base);
CREATE UNLOGGED TABLE quick (id INT PRIMARY KEY);
CREATE VIEW v AS SELECT 1;
"#;

/// A comment that nests in some dialects.
pub const V19: &str = r#"/* one /* two */ CREATE TABLE a (id INT); -- */
CREATE TABLE b (id INT);
"#;

/// Changes to tables, and unique indexes.
pub const V20: &str = r#"CREATE TABLE p (id INT PRIMARY KEY, code CHAR(3));
CREATE TABLE q (p_id INT, r_id INT, code TEXT, NOT NULL p_id, FOREIGN KEY (p_id) REFERENCES p, FOREIGN KEY (r_id) REFERENCES p);
CREATE UNIQUE INDEX q_p ON q (p_id);
CREATE UNIQUE INDEX q_r ON q (r_id) WHERE r_id > 0;
CREATE UNIQUE INDEX q_c ON q (lower(code));
ALTER TABLE p RENAME COLUMN code TO short;
ALTER TABLE q ALTER COLUMN r_id SET NOT NULL, ADD COLUMN IF NOT EXISTS note TEXT DEFAULT 'n';
ALTER TABLE nowhere ADD x INT;
"#;

/// A quote that is never closed.
pub const V25: &str = r#"CREATE TABLE a (id INT);
INSERT INTO a VALUES ('open);
CREATE TABLE b (id INT);
"#;

/// The scripts of the vectors that are told by their dialect's marks, and that a file's bytes or its mistakes make.
pub const MARKS: [&str; 6] = [
    "CREATE TABLE t (a serial, b text DEFAULT 'x'::text);",
    "CREATE TABLE t (a NUMBER, b VARCHAR2(3));",
    "CREATE TABLE `t` (a INT) ENGINE=InnoDB;",
    "CREATE TABLE [t] (a nvarchar(3));",
    "CREATE TABLE `t` (a nvarchar(3));",
    "CREATE TABLE t (note TEXT DEFAULT 'AUTO_INCREMENT');",
];

/// A script that holds data only.
pub const DATA_ONLY: &str = "INSERT INTO a VALUES (1);";

/// Every script of the vectors but [`MARKS`].
pub const ALL: [&str; 22] = [V1, V2, V3, V4, V5, V6, V7, V8, V9, V10, V11, V12, V13, V14, V15, V16, V17, V18, V19, V20, V25, DATA_ONLY];
