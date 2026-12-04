export function getSleepOverride (settings, now = new Date()) {
  const hour = now.getHours()
  const goSleepHour = settings.get('goSleepHour')
  const prepareSleepHour = settings.get('prepareSleepHour')

  if (hour >= goSleepHour) {
    return {
      mode: 'go-sleep',
      color: settings.get('goSleepColor')
    }
  }
  if (hour >= prepareSleepHour) {
    return {
      mode: 'prepare-sleep',
      color: settings.get('prepareSleepColor')
    }
  }
  return null
}
