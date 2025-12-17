<script lang="ts">
    import OrderBook from '$lib/components/Orderbook.svelte';
    import OrderEntry from '$lib/components/OrderEntry.svelte';
    import { market } from '$lib/market.svelte';
    import Tape from '$lib/components/Tape.svelte';

    let allBooks = $derived(Object.values(market.books));

    let carouselBox: HTMLDivElement;

    const scroll = (offset: number) => {
        if (carouselBox) {
            carouselBox.scrollBy({ left: offset, behavior: 'smooth' });
        }
    };
</script>

<div class="min-h-screen w-full bg-base-100 text-base-content p-6 flex flex-col gap-6">
    <div class="flex flex-col gap-6 p-6 justify-between items-center border border-base-300">
        <div class="flex justify-between items-center w-full left-0">
            {#if allBooks.length > 0}
                <div class="join">
                    <button class="join-item btn btn-sm btn-neutral" onclick={() => scroll(-300)}>«</button>
                    <button class="join-item btn btn-sm btn-neutral" onclick={() => scroll(300)}>»</button>
                </div>
            {/if}
        </div>

        {#if allBooks.length === 0}
            <div class="flex flex-col items-center justify-center h-64 border-2 border-dashed border-base-300 rounded-box text-base-content/40 mx-4">
                <span class="loading loading-ring loading-lg mb-4"></span>
                <p>Waiting for market feed...</p>
            </div>
        {:else}
            <div class="carousel carousel-center w-full space-x-4" bind:this={carouselBox}>
                {#each allBooks as book (book.symbol)}
                    <div class="carousel-item w-full md:w-1/2 lg:w-1/3 xl:w-1/4 justify-center">
                        <OrderBook {book} />
                    </div>
                {/each}
            </div>
        {/if}
    </div>
    <div class="w-full shrink-0 sticky top-4">
        <OrderEntry />
    </div>
    <div class="w-full">
        <div class="">
            <Tape trades={market.recentTrades} />
        </div>
    </div>
</div>
