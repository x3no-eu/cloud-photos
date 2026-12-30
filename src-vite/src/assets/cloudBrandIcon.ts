import fallbackIcon from './images/icon.png';

const localIcons = import.meta.glob('./private/Photos.png', {
  eager: true,
  query: '?url',
  import: 'default'
});

export default (
  localIcons['./private/Photos.png'] as string | undefined
) ?? fallbackIcon;
