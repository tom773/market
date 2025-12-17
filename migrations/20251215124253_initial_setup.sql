CREATE TABLE IF NOT EXISTS users_test (
    id SERIAL PRIMARY KEY,
    agent_id UUID UNIQUE NOT NULL,
    username VARCHAR(50) UNIQUE NOT NULL,
    email VARCHAR(100) UNIQUE NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE trades (
    id UUID PRIMARY KEY,
    symbol TEXT NOT NULL,
    price BIGINT NOT NULL,     
    quantity BIGINT NOT NULL,
    buyer_id UUID NOT NULL,
    seller_id UUID NOT NULL,
    transacted_at TIMESTAMPTZ NOT NULL
);

CREATE TABLE order_history (
    event_id UUID PRIMARY KEY,
    order_id UUID NOT NULL,
    symbol TEXT NOT NULL,
    side TEXT NOT NULL, 
    price BIGINT NOT NULL,
    quantity BIGINT NOT NULL,
    order_type TEXT NOT NULL, 
    action TEXT NOT NULL,     
    agent_id UUID NOT NULL,   
    created_at TIMESTAMPTZ NOT NULL
);

CREATE TABLE market_snapshots (
    id UUID PRIMARY KEY,
    symbol TEXT NOT NULL,
    bids JSONB NOT NULL,      
    asks JSONB NOT NULL,
    last_price BIGINT,
    mid_price DOUBLE PRECISION,
    captured_at TIMESTAMPTZ NOT NULL
);

CREATE INDEX idx_trades_symbol ON trades(symbol);
CREATE INDEX idx_trades_transacted_at ON trades(transacted_at);