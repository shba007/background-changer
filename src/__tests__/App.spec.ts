import { describe, expect, it, vi } from 'vite-plus/test'
import { mount } from '@vue/test-utils'
import { createPinia } from 'pinia'
import { createMemoryHistory, createRouter } from 'vue-router'
import CollectionView from '@/views/CollectionView.vue'
import { useWallpaperStore } from '@/stores/wallpaper'

describe('CollectionView', () => {
  it('renders loaded wallpapers without hearts or glassmorphism', async () => {
    const pinia = createPinia()
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/', name: 'collections', component: CollectionView },
        { path: '/wallpaper/:id', name: 'preview', component: { template: '<div />' } },
        { path: '/devices', name: 'devices', component: { template: '<div />' } },
      ],
    })

    const store = useWallpaperStore(pinia)
    vi.spyOn(store, 'loadRegistries').mockResolvedValue()
    store.items = [
      {
        id: 'teal-peaks',
        title: 'Deep Teal Peaks',
        author: 'Test',
        resolution: '4K',
        category: 'Mountains',
        url: 'https://example.com/peaks.jpg',
      },
    ]

    const wrapper = mount(CollectionView, {
      global: {
        plugins: [pinia, router],
      },
    })

    expect(wrapper.text()).toContain('Wallpaper')
    expect(wrapper.text()).toContain('1 item')
    expect(wrapper.text()).toContain('Deep Teal Peaks')
    expect(wrapper.html()).not.toContain('backdrop-blur')
  })
})