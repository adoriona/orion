<script setup lang="ts">
import { computed, ref } from "vue";
import icons from "../../gallery/src/art/icons.png";
import { cellBox, MATERIALS, PIECES, SUPPLIES } from "../../gallery/src/supplies";
import "../../gallery/src/style.css";

const turn = ref(0);
const selected = ref(SUPPLIES[0]);
const material = computed(() => MATERIALS[turn.value % MATERIALS.length]);
</script>

<template>
  <div :class="`screen ${material.toLowerCase()}`">
    <div class="supplies" data-focus-wrap="both">
      <button
        v-for="supply in SUPPLIES"
        :key="supply.name"
        :class="supply.name === selected.name ? 'slot selected' : 'slot'"
        @click="selected = supply"
      >
        <img class="icon" :src="icons" :style="{ objectViewBox: cellBox(supply.cell) }" />
        <span class="count">{{ supply.count }}</span>
      </button>
      <span class="total">{{ PIECES }}</span>
    </div>
    <div class="details">
      <img
        :key="selected.name"
        class="portrait"
        :src="icons"
        :style="{ objectViewBox: cellBox(selected.cell) }"
      />
      <span class="name">{{
        `${material} ${selected.name.toLowerCase()} of the old workshop`
      }}</span>
      <span class="material">{{ material }}</span>
      <p class="note">{{ selected.note }}</p>
      <button class="primary" @click="turn++">Change material</button>
    </div>
  </div>
</template>
