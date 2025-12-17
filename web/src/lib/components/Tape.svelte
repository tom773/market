<script lang="ts">
    import type { Transaction } from '$lib/market.svelte';
    import { fly } from 'svelte/transition';

    let { trades } = $props<{ trades: Transaction[] }>();

    const fmtPrice = (p: number) => `$${(p / 100).toFixed(2)}`;
    
    const fmtTime = (ts: number) => {
        const d = new Date(ts);
        return d.toLocaleTimeString('en-US', { 
            hour12: false, 
            hour: '2-digit', 
            minute:'2-digit', 
            second:'2-digit' 
        }) + `.${d.getMilliseconds().toString().padStart(3, '0')}`;
    };

    const shortId = (id: string) => typeof id === 'string' ? id.slice(0, 4) : '????';
</script>

<div class="card bg-neutral text-neutral-content shadow-xl border border-neutral/50 w-full col-span-full overflow-hidden font-mono text-xs">
    
    <div class="bg-neutral-focus p-2 px-4 flex justify-between items-center border-b border-white/5">
        <div class="flex items-center gap-3">
            <div class="relative flex h-2 w-2">
              <span class="animate-ping absolute inline-flex h-full w-full rounded-full bg-secondary opacity-75"></span>
              <span class="relative inline-flex rounded-full h-2 w-2 bg-secondary"></span>
            </div>
            <h3 class="font-bold tracking-widest text-white/90">MARKET_TAPE</h3>
        </div>
        <div class="text-[10px] text-white/40 uppercase">Global Feed</div>
    </div>

    <div class="grid grid-cols-12 gap-2 px-4 py-2 bg-black/20 text-white/30 font-bold uppercase tracking-wider border-b border-white/5 select-none">
        <div class="col-span-2">Time</div>
        <div class="col-span-2">Symbol</div> <div class="col-span-1 text-center">Side</div>
        <div class="col-span-2 text-right">Price</div>
        <div class="col-span-1 text-right">Qty</div>
        <div class="col-span-3 text-right">Tx ID</div>
        <div class="col-span-1 text-right">Ref</div>
    </div>

    <div class="flex flex-col h-64 overflow-y-auto custom-scrollbar scroll-smooth">
        {#each trades as trade (trade.transaction_id)}
            {@const isBuy = trade.taker_side.toUpperCase() === 'BUY'}
            {@const sideColor = isBuy ? 'text-success' : 'text-error'}
            {@const bgHover = isBuy ? 'hover:bg-success/5' : 'hover:bg-error/5'}

            <div 
                in:fly={{ y: -10, duration: 200 }}
                class="grid grid-cols-12 gap-2 px-4 py-1.5 border-b border-white/5 {bgHover} transition-colors items-center group cursor-default"
            >
                <div class="col-span-2 text-white/50">{fmtTime(trade.timestamp)}</div>
                
                <div class="col-span-2 font-bold text-white/80">{trade.symbol}</div>

                <div class="col-span-1 text-center">
                    <span class={`badge badge-xs border-0 font-bold px-1.5 ${isBuy ? 'bg-success/20 text-success' : 'bg-error/20 text-error'}`}>
                        {trade.taker_side.substring(0, 1)}
                    </span>
                </div>

                <div class={`col-span-2 text-right font-bold ${sideColor}`}>
                    {fmtPrice(trade.price)}
                </div>

                <div class="col-span-1 text-right text-white/80 font-medium">
                    {trade.quantity}
                </div>

                <div class="col-span-3 text-right text-white/30 truncate" title={trade.transaction_id}>
                    {trade.transaction_id}
                </div>

                <div class="col-span-1 flex justify-end">
                    <div class="tooltip tooltip-left" data-tip={`Maker: ${shortId(trade.maker_order_id)}... | Taker: ${shortId(trade.taker_order_id)}...`}>
                        <button class="btn btn-xs btn-circle btn-ghost text-white/20 group-hover:text-white/60 min-h-0 h-5 w-5 border border-white/10">
                            ?
                        </button>
                    </div>
                </div>
            </div>
        {/each}
        
        {#if trades.length === 0}
            <div class="flex-1 flex items-center justify-center text-white/20 italic">
            </div>
        {/if}
    </div>
</div>

<style>
    .custom-scrollbar::-webkit-scrollbar { width: 6px; }
    .custom-scrollbar::-webkit-scrollbar-track { background: rgba(0, 0, 0, 0.1); }
    .custom-scrollbar::-webkit-scrollbar-thumb { background: rgba(255, 255, 255, 0.1); border-radius: 3px; }
    .custom-scrollbar::-webkit-scrollbar-thumb:hover { background: rgba(255, 255, 255, 0.2); }
</style>