import { createRouter, createWebHistory } from 'vue-router'
import CollectionView from '@/views/CollectionView.vue'
import PreviewView from '@/views/PreviewView.vue'
import DevicesView from '@/views/DevicesView.vue'
import SettingsView from '@/views/SettingsView.vue'

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes: [
    {
      path: '/',
      name: 'collections',
      component: CollectionView,
    },
    {
      path: '/wallpaper/:id',
      name: 'preview',
      component: PreviewView,
      props: true,
    },
    {
      path: '/devices',
      name: 'devices',
      component: DevicesView,
    },
    {
      path: '/settings',
      name: 'settings',
      component: SettingsView,
    },
  ],
})

export default router