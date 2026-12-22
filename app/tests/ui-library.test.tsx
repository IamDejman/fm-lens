// The design system's components: what each renders and how it behaves, so that every screen built from them gets the
// same markup, keyboard handling and focus rules.

import { expect, test, vi } from 'vitest';
import { fireEvent, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { useState } from 'react';
import {
  Banner,
  Button,
  Dialog,
  DialogBody,
  DialogFoot,
  DialogHead,
  DropMenu,
  Hint,
  IconButton,
  Input,
  MenuItem,
  Note,
  Select,
  Tag,
  TextArea,
  cx,
} from '../src/ui';

test('cx joins the class names that are set and drops the rest', () => {
  expect(cx('a', false, null, undefined, '', 'b')).toBe('a b');
  expect(cx(false, '')).toBeUndefined();
});

test('a button is type="button" unless told otherwise, and its variant is its class', () => {
  render(
    <form onSubmit={(event) => event.preventDefault()}>
      <Button>Plain</Button>
      <Button variant="primary" className="wide">Main</Button>
      <Button variant="danger">Remove</Button>
      <Button type="submit">Send</Button>
    </form>,
  );
  const plain = screen.getByRole('button', { name: 'Plain' });
  expect(plain.getAttribute('type')).toBe('button');
  expect(plain.hasAttribute('class')).toBe(false);
  expect(screen.getByRole('button', { name: 'Main' }).className).toBe('primary wide');
  expect(screen.getByRole('button', { name: 'Remove' }).className).toBe('danger');
  expect(screen.getByRole('button', { name: 'Send' }).getAttribute('type')).toBe('submit');
});

test('an icon button is named by its label and keeps its hover text only when given one', () => {
  const onClick = vi.fn();
  render(
    <>
      <IconButton label="Close" className="x" onClick={onClick}><svg /></IconButton>
      <IconButton label="Pin" title="Pin it"><svg /></IconButton>
    </>,
  );
  const close = screen.getByRole('button', { name: 'Close' });
  expect(close.className).toBe('icon-button x');
  expect(close.hasAttribute('title')).toBe(false);
  fireEvent.click(close);
  expect(onClick).toHaveBeenCalledOnce();
  expect(screen.getByRole('button', { name: 'Pin' }).getAttribute('title')).toBe('Pin it');
});

test('fields pass every prop and their ref through to the native element', async () => {
  let input: HTMLInputElement | null = null;
  function Harness() {
    const [value, setValue] = useState('a');
    return (
      <>
        <Input ref={(el) => { input = el; }} aria-label="Name" className="edit-input" value={value} onChange={(e) => setValue(e.target.value)} />
        <Select aria-label="Pick" defaultValue="2"><option value="1">One</option><option value="2">Two</option></Select>
        <TextArea aria-label="Words" defaultValue="hi" />
      </>
    );
  }
  render(<Harness />);
  const name = screen.getByRole('textbox', { name: 'Name' });
  expect(input).toBe(name);
  expect(name.className).toBe('edit-input');
  await userEvent.type(name, 'b');
  expect(name).toHaveProperty('value', 'ab');
  expect(screen.getByRole('combobox', { name: 'Pick' })).toHaveProperty('value', '2');
  expect(screen.getByRole('textbox', { name: 'Words' }).tagName).toBe('TEXTAREA');
});

test('notices render their classes and tones', () => {
  render(
    <>
      <Banner role="alert">Failed</Banner>
      <Note>Quiet</Note>
      <Note tone="error" as="div">Wrong</Note>
      <Hint tone="error">Hint</Hint>
      <Tag tone="you">You</Tag>
      <Tag>Plain</Tag>
      <ul><Tag as="li">Listed trait</Tag></ul>
    </>,
  );
  expect(screen.getByRole('alert').className).toBe('banner');
  expect(screen.getByText('Quiet').tagName).toBe('P');
  expect(screen.getByText('Quiet').className).toBe('note');
  expect(screen.getByText('Wrong').tagName).toBe('DIV');
  expect(screen.getByText('Wrong').className).toBe('note error');
  expect(screen.getByText('Hint').className).toBe('hint error');
  expect(screen.getByText('You').className).toBe('tag you');
  expect(screen.getByText('Plain').className).toBe('tag');
  expect(screen.getByRole('listitem').className).toBe('tag');
});

function DialogHarness(props: { closeOnBackdrop?: boolean; canClose?: boolean; onClose?: () => void }) {
  const [open, setOpen] = useState(true);
  const close = () => {
    props.onClose?.();
    setOpen(false);
  };
  return (
    <>
      <button>Behind</button>
      {open && (
        <Dialog labelledBy="t" describedBy="d" onClose={close} canClose={props.canClose} closeOnBackdrop={props.closeOnBackdrop} busy className="move-dialog">
          <DialogHead><h2 id="t">Title</h2></DialogHead>
          <DialogBody><p id="d">About</p><Button>First</Button></DialogBody>
          <DialogFoot><Button variant="primary">Last</Button></DialogFoot>
        </Dialog>
      )}
    </>
  );
}

test('a dialog is a labelled modal box over a backdrop, in head, body and foot', () => {
  render(<DialogHarness />);
  const dialog = screen.getByRole('dialog', { name: 'Title' });
  expect(dialog.className).toBe('modal move-dialog');
  expect(dialog.getAttribute('aria-modal')).toBe('true');
  expect(dialog.getAttribute('aria-describedby')).toBe('d');
  expect(dialog.getAttribute('aria-busy')).toBe('true');
  expect(dialog.getAttribute('tabindex')).toBe('-1');
  expect(dialog.parentElement?.className).toBe('modal-backdrop');
  expect(dialog.parentElement?.parentElement).toBe(document.body);
  expect(dialog.querySelector(':scope > header.modal-head')).not.toBeNull();
  expect(dialog.querySelector(':scope > div.modal-body')).not.toBeNull();
  expect(dialog.querySelector(':scope > footer.modal-foot')).not.toBeNull();
});

test('a dialog keeps Tab inside it and closes on Escape', async () => {
  render(<DialogHarness />);
  screen.getByRole('button', { name: 'Last' }).focus();
  await userEvent.tab();
  expect(document.activeElement).toBe(screen.getByRole('button', { name: 'First' }));
  await userEvent.keyboard('{Escape}');
  expect(screen.queryByRole('dialog')).toBeNull();
});

test('Escape waits while a dialog cannot close', async () => {
  render(<DialogHarness canClose={false} />);
  await userEvent.keyboard('{Escape}');
  expect(screen.getByRole('dialog')).not.toBeNull();
});

test('a press beside the box closes the dialog only when asked to', () => {
  const onClose = vi.fn();
  const { unmount } = render(<DialogHarness onClose={onClose} />);
  fireEvent.mouseDown(screen.getByRole('dialog').parentElement!);
  expect(onClose).not.toHaveBeenCalled();
  unmount();
  render(<DialogHarness closeOnBackdrop onClose={onClose} />);
  fireEvent.mouseDown(screen.getByRole('dialog'));
  expect(onClose).not.toHaveBeenCalled();
  fireEvent.mouseDown(screen.getByRole('dialog').parentElement!);
  expect(onClose).toHaveBeenCalledOnce();
});

test('a drop menu opens from its button, moves by arrow keys and gives focus back on Escape', async () => {
  const picked = vi.fn();
  render(
    <DropMenu label="Lists" menuLabel="Lists menu" className="rail-lists">
      {(close) => (
        <>
          <MenuItem onClick={() => { close(); picked('a'); }}>Alpha</MenuItem>
          <MenuItem checked onClick={() => { close(); picked('b'); }}>Beta</MenuItem>
          <MenuItem checked={false}>Gamma</MenuItem>
        </>
      )}
    </DropMenu>,
  );
  const button = screen.getByRole('button', { name: 'Lists' });
  await userEvent.click(button);
  const menu = screen.getByRole('menu', { name: 'Lists menu' });
  expect(screen.getByRole('menuitem', { name: 'Alpha' }).getAttribute('tabindex')).toBe('-1');
  const beta = screen.getByRole('menuitemradio', { name: 'Beta' });
  expect(beta.getAttribute('aria-checked')).toBe('true');
  expect(screen.getByRole('menuitemradio', { name: 'Gamma' }).getAttribute('aria-checked')).toBe('false');
  expect(document.activeElement).toBe(beta);
  fireEvent.keyDown(menu, { key: 'ArrowDown' });
  expect(document.activeElement).toBe(screen.getByRole('menuitemradio', { name: 'Gamma' }));
  fireEvent.keyDown(menu, { key: 'Home' });
  expect(document.activeElement).toBe(screen.getByRole('menuitem', { name: 'Alpha' }));
  fireEvent.keyDown(menu, { key: 'Escape' });
  expect(screen.queryByRole('menu')).toBeNull();
  expect(document.activeElement).toBe(button);
  await userEvent.click(button);
  await userEvent.click(screen.getByRole('menuitem', { name: 'Alpha' }));
  expect(picked).toHaveBeenCalledWith('a');
  expect(screen.queryByRole('menu')).toBeNull();
});

test('a dialog hands on what is dragged over it and dropped on it', () => {
  const [over, drop] = [vi.fn(), vi.fn()];
  render(
    <Dialog labelledBy="t" onClose={vi.fn()} onDragOver={over} onDrop={drop}>
      <DialogHead><h2 id="t">Report</h2></DialogHead>
    </Dialog>,
  );
  fireEvent.dragOver(screen.getByRole('dialog'));
  fireEvent.drop(screen.getByRole('dialog'));
  expect(over).toHaveBeenCalledOnce();
  expect(drop).toHaveBeenCalledOnce();
});

test('an icon menu is named by its label, has no chevron and can line up with the end of its button', async () => {
  render(
    <DropMenu icon align="end" label={<svg data-testid="dots" />} menuLabel="Actions for Ada" className="row-menu">
      {() => <MenuItem>Make captain</MenuItem>}
    </DropMenu>,
  );
  const button = screen.getByRole('button', { name: 'Actions for Ada' });
  expect(button.className).toBe('icon-button row-menu');
  expect(button.querySelector('.drop-chevron')).toBeNull();
  expect(screen.getByTestId('dots')).toBeTruthy();
  await userEvent.click(button);
  const menu = screen.getByRole('menu', { name: 'Actions for Ada' });
  expect(menu.style.right).not.toBe('');
  expect(menu.style.left).toBe('');
});
