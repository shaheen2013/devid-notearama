TRUNCATE TABLE users CASCADE;

INSERT INTO users (email, email_verified, password, username, role_id, sitemap, first_name, last_name, city, state, country, phone, mobile) VALUES
('dave@notearama.com', TRUE, 'OAuth', 'dnagy', 3, '', 'David', 'Nagy', 'Escondito', 'California', 'United States', NULL, '4083152563'),
('user@notearama.com', TRUE, 'OAuth', 'notearama', 3, '', 'Note', 'Arama', 'Website', 'Cyberspace', 'World', NULL, '5555555555');