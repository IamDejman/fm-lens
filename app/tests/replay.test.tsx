import { expect, test } from 'vitest';
import { strings } from '../src/i18n';
import { maskText } from '../src/replay';

test('a recording keeps the app\'s own labels and numbers and masks the rest', () => {
  const label = strings.app.usageLabel;
  expect(maskText(label)).toBe(label);
  expect(maskText(`  ${label}\n`)).toBe(`  ${label}\n`);
  expect(maskText('17')).toBe('17');
  expect(maskText('£2.5 - 12/03/2027')).toBe('£2.5 - 12/03/2027');
  expect(maskText('')).toBe('');

  expect(maskText('Ada Okafor - Arsenal')).toBe('*** ****** * *******');
  expect(maskText('Bukayo Saka')).toBe('****** ****');
  expect(maskText('Saved to /Users/ada/Documents/FM Lens')).toBe('***** ** *********************** ****');
  expect(maskText('ada@example.com')).toBe('***************');
  expect(maskText('£2.5M')).toBe('*****');
  expect(maskText(`${label} Ada`)).toBe(`${label} Ada`.replace(/\S/g, '*'));
});
