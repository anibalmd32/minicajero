CREATE FUNCTION create_business_counters() RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    INSERT INTO business_counters (business_id) VALUES (NEW.id);
    RETURN NEW;
END;
$$;

CREATE TRIGGER businesses_create_counters
    AFTER INSERT ON businesses
    FOR EACH ROW EXECUTE FUNCTION create_business_counters();
