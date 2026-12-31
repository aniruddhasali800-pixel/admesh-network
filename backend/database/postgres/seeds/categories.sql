INSERT INTO ad_categories(code, label) VALUES ('general','General'), ('technology','Technology'), ('games','Games') ON CONFLICT DO NOTHING;
