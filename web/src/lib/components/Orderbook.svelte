<script lang="ts">
    import type { OrderBookState } from '$lib/market.svelte';
    import { fmtSymbol } from '$lib/utils';

    let { book } = $props<{ book: OrderBookState }>();
    const fmtPrice = (p: number) => `$${(p / 100).toFixed(2)}`;
    
    let maxVol = $derived(Math.max(...book.bids.map((b: any) => b.quantity), ...book.asks.map((a: any) => a.quantity), 1));
</script>

<div class="card bg-base-200 shadow-xl border border-base-300 w-full max-w-md overflow-hidden">
    <div class="bg-base-300 p-3 flex justify-between items-center border-b border-base-100">
        <h3 class="font-bold text-lg tracking-wider text-primary">{fmtSymbol(book.symbol)}</h3>
        <div class="text-right">
            <div class="text-xs text-base-content/60">Mid Price</div>
            <div class="font-light">{fmtPrice(book.midPrice)}</div>
        </div>
    </div>

    <div class="flex flex-col font-light text-sm min-h-[200px] overflow-y-auto custom-scrollbar">
        <div class="flex flex-col-reverse justify-end pb-1">
            {#each book.asks as ask}
                <div class="relative flex justify-between items-center px-4 py-0.5 hover:bg-base-100/50">
                    <div class="absolute left-0 top-0 bottom-0 bg-error/10 z-0 transition-all duration-300" style="width: {(ask.quantity / maxVol) * 100}%"></div>

                    <span class="z-10 text-error font-medium">{fmtPrice(ask.price)}</span>
                    <span class="z-10 text-base-content/80">{ask.quantity}</span>
                </div>
            {/each}
        </div>
        {#if book.asks.length != 0 && book.bids.length != 0}
            <div class="py-1 my-1 bg-base-100 text-center text-xs text-base-content/40 border-y border-base-300">SPREAD</div>
        {:else}
            <div class="py-4 text-center text-base-content/50">No Orders</div>
        {/if}

        <div class="flex flex-col pt-1">
            {#each book.bids as bid}
                <div class="relative flex justify-between items-center px-4 py-0.5 hover:bg-base-100/50">
                    <div class="absolute left-0 top-0 bottom-0 bg-success/10 z-0 transition-all duration-300" style="width: {(bid.quantity / maxVol) * 100}%"></div>

                    <span class="z-10 text-success font-medium">{fmtPrice(bid.price)}</span>
                    <span class="z-10 text-base-content/80">{bid.quantity}</span>
                </div>
            {/each}
        </div>
    </div>
</div>

<style>
    /* Hide scrollbar for cleaner look */
    .custom-scrollbar::-webkit-scrollbar {
        width: 4px;
    }
    .custom-scrollbar::-webkit-scrollbar-track {
        background: transparent;
    }
    .custom-scrollbar::-webkit-scrollbar-thumb {
        background: oklch(var(--n));
        border-radius: 4px;
    }
</style>
