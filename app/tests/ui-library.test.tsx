// The design system's components: what each renders and how it behaves, so that every screen built from them gets the
// same markup, keyboard handling and focus rules.

import { expect, test, vi } from 'vitest';
import { act, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { useRef, useState } from 'react';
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
  MenuSeparator,
  MoreMenu,
  Note,
  PickList,
  SearchBox,
  SearchList,
  Segmented,
  Select,
  Tabs,
  Tag,
  TextArea,
  cx,
  useDialogReturn,
  useSearch,
  type Found,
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

test('a segmented switch marks the choice in effect and reports each press', async () => {
  const onPick = vi.fn();
  const segments = [{ value: 1, label: 'One' }, { value: 2, label: 'Deux', lang: 'fr' }];
  const { rerender } = render(<Segmented aria-label="Team" className="wide" segments={segments} value={1} onPick={onPick} />);
  const group = screen.getByRole('group', { name: 'Team' });
  expect(group.className).toBe('segmented wide');
  const [one, two] = within(group).getAllByRole('button');
  expect(one.getAttribute('aria-pressed')).toBe('true');
  expect(two.getAttribute('aria-pressed')).toBe('false');
  expect(two.getAttribute('lang')).toBe('fr');
  await userEvent.click(two);
  expect(onPick).toHaveBeenLastCalledWith(2);
  rerender(<Segmented aria-label="Team" segments={segments} value={2} disabled onPick={onPick} />);
  expect(two.getAttribute('aria-pressed')).toBe('true');
  await userEvent.click(one);
  expect(onPick).toHaveBeenCalledOnce();
});

test('a search box is a field in a frame that a click anywhere focuses', async () => {
  let input: HTMLInputElement | null = null;
  render(<SearchBox ref={(el) => { input = el; }} boxClassName="wide" aria-label="Find a club" />);
  const field = screen.getByRole('textbox', { name: 'Find a club' });
  expect(input).toBe(field);
  expect(field.getAttribute('spellcheck')).toBe('false');
  const frame = field.parentElement!;
  expect(frame.className).toBe('search wide');
  await userEvent.click(frame);
  expect(document.activeElement).toBe(field);
});

const PICK_TEXT = {
  searching: 'Searching',
  failed: (error: string) => `Failed: ${error}`,
  empty: (query: string) => `Nothing for ${query}`,
  more: (count: number) => `${count} more`,
};

function SearchHarness({ read, onPick, busy }: { read: (query: string) => Promise<Found<string>>; onPick: (row: string) => void; busy?: boolean }) {
  const search = useSearch(read);
  return (
    <SearchList search={search} searchLabel="Search" placeholder="Type" label="Results" text={PICK_TEXT} optionKey={(row) => row} onPick={onPick} busy={busy}>
      {(row) => row}
    </SearchList>
  );
}

const highlighted = () => screen.getAllByRole('option').filter((row) => row.getAttribute('aria-selected') === 'true').map((row) => row.textContent);

test('a search list moves its highlight by arrow keys while the search box keeps focus, and Enter picks', async () => {
  const onPick = vi.fn();
  render(<SearchHarness read={async () => ({ rows: ['Ajax', 'Bern', 'Celtic'], total: 5 })} onPick={onPick} />);
  expect(screen.getByRole('status').textContent).toBe('Searching');
  await screen.findByRole('option', { name: 'Ajax' });
  expect(screen.getByRole('status').textContent).toBe('2 more');
  const box = screen.getByRole('combobox', { name: 'Search' });
  expect(box.getAttribute('aria-controls')).toBe(screen.getByRole('listbox', { name: 'Results' }).id);
  box.focus();
  expect(highlighted()).toEqual(['Ajax']);
  await userEvent.keyboard('{ArrowUp}');
  expect(highlighted()).toEqual(['Celtic']);
  expect(box.getAttribute('aria-activedescendant')).toBe(screen.getByRole('option', { name: 'Celtic' }).id);
  await userEvent.keyboard('{ArrowDown}{ArrowDown}{Enter}');
  expect(onPick).toHaveBeenLastCalledWith('Bern');
  await userEvent.click(screen.getByRole('option', { name: 'Ajax' }));
  expect(onPick).toHaveBeenLastCalledWith('Ajax');
  expect(document.activeElement).toBe(box);
});

test('Enter waits for the answer to what is typed, and an answer to older text is dropped', async () => {
  const answers = new Map<string, (found: Found<string>) => void>();
  const read = vi.fn((query: string) => new Promise<Found<string>>((resolve) => { answers.set(query, resolve); }));
  const onPick = vi.fn();
  render(<SearchHarness read={read} onPick={onPick} />);
  await waitFor(() => expect(read).toHaveBeenCalledWith(''));
  await act(async () => answers.get('')!({ rows: ['Ajax'] }));
  const box = screen.getByRole('combobox');
  await userEvent.type(box, 'be{Enter}');
  expect(onPick).not.toHaveBeenCalled();
  expect(screen.getByRole('listbox').parentElement!.getAttribute('aria-busy')).toBe('true');
  await waitFor(() => expect(read).toHaveBeenLastCalledWith('be'));
  await userEvent.type(box, 'r');
  await act(async () => answers.get('be')!({ rows: ['Benfica'] }));
  expect(screen.queryByRole('option', { name: 'Benfica' })).toBeNull();
  await waitFor(() => expect(read).toHaveBeenLastCalledWith('ber'));
  await act(async () => answers.get('ber')!({ rows: ['Bern'] }));
  await userEvent.keyboard('{Enter}');
  expect(onPick).toHaveBeenCalledExactlyOnceWith('Bern');
});

test('a search list says when nothing was found and why a search failed', async () => {
  const read = async (query: string): Promise<Found<string>> => {
    if (query === 'x') {
      throw new Error('no game');
    }
    return { rows: [] };
  };
  render(<SearchHarness read={read} onPick={vi.fn()} busy />);
  const note = screen.getByRole('status');
  await waitFor(() => expect(note.textContent).toBe('Nothing for '));
  expect(note.className).toBe('pick-note');
  expect(screen.getByRole('combobox')).toHaveProperty('readOnly', true);
  fireEvent.change(screen.getByRole('combobox'), { target: { value: 'x' } });
  await waitFor(() => expect(note.textContent).toBe('Failed: no game'));
  expect(note.className).toBe('pick-note error');
});

test('a pick list takes focus itself, and Space picks as Enter does', async () => {
  const onPick = vi.fn();
  const read = async () => ({ rows: ['Ada', 'Bo'] });
  function Harness() {
    const list = useRef<HTMLUListElement>(null);
    return (
      <PickList search={useSearch(read)} listRef={list} label="Board" text={PICK_TEXT} optionKey={(row) => row} onPick={onPick} scrolls>
        {(row) => row}
      </PickList>
    );
  }
  render(<Harness />);
  await screen.findByRole('option', { name: 'Ada' });
  const list = screen.getByRole('listbox', { name: 'Board' });
  expect(list.parentElement!.className).toBe('pick-list scrolls');
  await userEvent.tab();
  expect(document.activeElement).toBe(list);
  await userEvent.keyboard('{ArrowDown} ');
  expect(onPick).toHaveBeenLastCalledWith('Bo');
  await userEvent.keyboard('{ArrowDown}{Enter}');
  expect(onPick).toHaveBeenLastCalledWith('Ada');
});

test('tabs open by click and arrow keys, pass over a locked one, and only the open one is a Tab stop', async () => {
  function Harness() {
    const [tab, setTab] = useState<'a' | 'b' | 'c'>('a');
    return (
      <Tabs
        tabs={['a', 'b', 'c']}
        tab={tab}
        base="club"
        label="Club"
        names={{ a: 'Overview', b: 'Squad', c: 'Staff' }}
        locked={(id) => (id === 'b' ? 'Finish editing first' : undefined)}
        onSelect={setTab}
        end={<Button>Max</Button>}
      />
    );
  }
  render(<Harness />);
  const [overview, squad, staff] = within(screen.getByRole('tablist', { name: 'Club' })).getAllByRole('tab');
  expect(overview.id).toBe('club-a');
  expect(overview.getAttribute('aria-controls')).toBe('club-panel');
  expect([overview, squad, staff].map((tab) => tab.tabIndex)).toEqual([0, -1, -1]);
  expect(squad).toHaveProperty('disabled', true);
  expect(squad.title).toBe('Finish editing first');
  overview.focus();
  await userEvent.keyboard('{ArrowRight}');
  expect(staff.getAttribute('aria-selected')).toBe('true');
  expect(document.activeElement).toBe(staff);
  await userEvent.keyboard('{ArrowRight}');
  expect(document.activeElement).toBe(overview);
  await userEvent.click(staff);
  expect([overview, squad, staff].map((tab) => tab.tabIndex)).toEqual([-1, -1, 0]);
});

function RenameAction() {
  const [open, setOpen] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  useDialogReturn(open, button);
  return (
    <>
      <Button ref={button} onClick={() => setOpen(true)}>Rename</Button>
      {open && (
        <Dialog labelledBy="rename" onClose={() => setOpen(false)}>
          <DialogHead><h2 id="rename">New name</h2></DialogHead>
        </Dialog>
      )}
    </>
  );
}

test('a more menu closes as an action opens its dialog, keeps the dialog, and takes focus back after it', async () => {
  render(<MoreMenu label="More"><RenameAction /><MenuSeparator /><Button>Remove</Button></MoreMenu>);
  const more = screen.getByRole('button', { name: 'More' });
  expect(more.getAttribute('aria-expanded')).toBe('false');
  expect(screen.queryByRole('button', { name: 'Rename' })).toBeNull();
  await userEvent.click(more);
  expect(screen.getByRole('separator').className).toBe('menu-separator');
  await userEvent.click(screen.getByRole('button', { name: 'Rename' }));
  expect(screen.getByRole('dialog', { name: 'New name' })).toBeTruthy();
  expect(more.getAttribute('aria-expanded')).toBe('false');
  await userEvent.keyboard('{Escape}');
  expect(screen.queryByRole('dialog')).toBeNull();
  expect(document.activeElement).toBe(more);
});

// Once a select with a label that was mounted under display: none is shown, WebKit leaves every dialog out of the
// accessibility tree. jsdom has no such tree, so this holds the closed panel to what avoids it.
test('a closed more menu is out of sight and reach without display: none', async () => {
  render(<MoreMenu label="Actions"><label>Set all to <Select><option>20</option></Select></label></MoreMenu>);
  const select = document.querySelector('select');
  const underDisplayNone = () => {
    for (let el: Element | null = select; el; el = el.parentElement) {
      if (getComputedStyle(el).display === 'none') return true;
    }
    return false;
  };
  expect(underDisplayNone()).toBe(false);
  expect(screen.queryByRole('combobox')).toBeNull();
  await userEvent.click(screen.getByRole('button', { name: 'Actions' }));
  expect(screen.getByRole('combobox', { name: 'Set all to' })).toBe(select);
  await userEvent.click(screen.getByRole('button', { name: 'Actions' }));
  expect(underDisplayNone()).toBe(false);
  expect(screen.queryByRole('combobox')).toBeNull();
});

test('a more menu closes on Escape, with focus back on its button, and on a press elsewhere', async () => {
  render(<><MoreMenu label="More"><Button>Remove</Button></MoreMenu><p>Elsewhere</p></>);
  const more = screen.getByRole('button', { name: 'More' });
  await userEvent.click(more);
  screen.getByRole('button', { name: 'Remove' }).focus();
  await userEvent.keyboard('{Escape}');
  expect(more.getAttribute('aria-expanded')).toBe('false');
  expect(document.activeElement).toBe(more);
  await userEvent.click(more);
  await userEvent.click(screen.getByText('Elsewhere'));
  expect(more.getAttribute('aria-expanded')).toBe('false');
});
