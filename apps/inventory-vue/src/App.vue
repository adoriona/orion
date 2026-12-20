<script setup lang="ts">
import { useHostEvent, useHostState } from "@adoriona/orion-vue";
import { computed, ref } from "vue";
import Details from "./Details.vue";
import ItemCard from "./ItemCard.vue";
import "./style.css";

const gold = useHostState("inventory.gold");
const items = useHostState("inventory.items");
const hp = useHostState("player.hp");
const selectedSlot = ref(0);
const message = ref("");
useHostEvent("inventory.gained", ({ name, count }) => {
  message.value = `Found ${count} ${name}`;
});
const list = computed(() => items.value ?? []);
const selected = computed(
  () => list.value.find((item) => item.slot === selectedSlot.value) ?? list.value[0],
);
</script>

<template>
  <div class="inventory">
    <div class="header">
      <span class="title">Inventory</span>
      <span class="hp">HP {{ hp ?? 0 }}</span>
      <span class="gold">{{ gold ?? 0 }} gold</span>
    </div>
    <div class="body">
      <div class="grid">
        <ItemCard
          v-for="item in list"
          :key="item.slot"
          :item="item"
          :selected="item === selected"
          @select="selectedSlot = item.slot"
        />
      </div>
      <Details :item="selected" @result="message = $event" />
    </div>
    <span class="message">{{ message }}</span>
  </div>
</template>
