import { decode } from '@msgpack/msgpack';


export interface Level {
    price: number;
    quantity: number;
}

export interface OrderBookState {
    symbol: string;
    bids: Level[];
    asks: Level[];
    lastPrice?: number; // Optional because it's Option<u64>
    midPrice?: number;
}

export interface Transaction {
    transaction_id: string;
    taker_order_id: string;
    maker_order_id: string;
    price: number;
    quantity: number;
    taker_side: 'Buy' | 'Sell';
    timestamp: number;
    symbol: string;
}

export interface MatchResult {
    order_id: number;
    remaining_quantity: number;
    is_complete: boolean;
    transactions: Transaction[];
    filled_order_ids: number[];
}

export interface TradeResult {
    symbol: string;
    match_result: MatchResult;
}

export type MarketEvent =
    | { type: 'Snapshot'; payload: OrderBookState }
    | { type: 'Trade'; payload: TradeResult };


class MarketStore {
    connected = $state(false);
    books = $state<Record<string, OrderBookState>>({});
    recentTrades = $state<Transaction[]>([]);

    private ws: WebSocket | null = null;
    private url: string;

    constructor(url: string) {
        this.url = url;
    }

    connect() {
        this.ws = new WebSocket(this.url);
        this.ws.binaryType = 'arraybuffer';

        this.ws.onopen = () => {
            this.connected = true;
            console.log('Market Uplink Established');
        };

        this.ws.onclose = () => {
            this.connected = false;
            setTimeout(() => this.connect(), 1000);
        };

        this.ws.onmessage = async (event) => {
            try {
                const data = decode(new Uint8Array(event.data)) as MarketEvent;
                this.handleEvent(data);
            } catch (err) {
                console.error("Failed to decode market data", err);
            }
        };
    }

    handleEvent(event: MarketEvent) {
        if (event.type === 'Snapshot') {
            const snap = event.payload;
            this.books[snap.symbol] = snap;
        } else if (event.type === 'Trade') {
            this.handleTrade(event.payload);
        }
    }


    handleTrade(trade: TradeResult) {
        // @ts-ignore
        const rawTransactions = trade.match_result.transactions.transactions;

        const cleanTransactions = rawTransactions.map((t: any) => ({
            ...t,
            transaction_id: stringifyUuid(t.transaction_id),
            symbol: trade.symbol
        }));

        this.recentTrades.unshift(...cleanTransactions);
        if (this.recentTrades.length > 50) this.recentTrades.length = 50;
    }
    placeOrder(order: { symbol: string, side: 'Buy' | 'Sell', order_type: 'Limit' | 'Market', price: number, quantity: number }) {
        if (!this.ws || this.ws.readyState !== WebSocket.OPEN) {
            console.warn("Cannot place order: Socket not connected");
            return;
        }

        // Structure needs to match your Rust Backend deserialization
        const payload = {
            type: "PlaceOrder", 
            payload: order
        };
        
        this.ws.send(JSON.stringify(payload)); 
        
        console.log("Order Sent:", payload);
    }
}

function stringifyUuid(bytes: any): string {
    if (typeof bytes === 'string') return bytes;

    const arr = Object.values(bytes) as number[];

    return arr.map(b => b.toString(16).padStart(2, '0')).join('')
        .replace(/^(.{8})(.{4})(.{4})(.{4})(.{12})$/, '$1-$2-$3-$4-$5');
}
export const market = new MarketStore('ws://localhost:3000/ws');