/**
 * Passbolt ~ Open source password manager for teams
 * Copyright (c) Passbolt SA (https://www.passbolt.com)
 *
 * Licensed under GNU Affero General Public License version 3 of the or any later version.
 * For full copyright and license information, please see the LICENSE.txt
 * Redistributions of files must retain the above copyright notice.
 *
 * @copyright     Copyright (c) Passbolt SA (https://www.passbolt.com)
 * @license       https://opensource.org/licenses/AGPL-3.0 AGPL License
 * @link          https://www.passbolt.com Passbolt(tm)
 * @since         1.0.0
 */

// Import the polyfill to register event listeners and expose classes via side effect
require('./dragAndDropPolyfill');

describe('dragAndDropPolyfill', () => {
  describe('MockDataTransfer', () => {
    beforeEach(() => {
      /*
       * MockDataTransfer is not exported, so we obtain it from a drag event
       * by simulating a drag. Instead, we test through the polyfill behavior.
       * For direct unit tests of MockDataTransfer, we trigger a drag and capture dataTransfer.
       */
    });

    it('should create a MockDataTransfer with setData/getData on dragstart', () => {
      expect.assertions(2);
      const draggable = document.createElement('div');
      draggable.setAttribute('draggable', 'true');
      document.body.appendChild(draggable);

      let capturedDataTransfer;
      draggable.addEventListener('dragstart', event => {
        capturedDataTransfer = event.dataTransfer;
        capturedDataTransfer.setData('text/plain', 'hello');
      });

      // Simulate mousedown
      const mousedownEvent = new MouseEvent('mousedown', {
        bubbles: true, cancelable: true, clientX: 50, clientY: 50, button: 0,
      });
      draggable.dispatchEvent(mousedownEvent);

      // Simulate mousemove beyond 5px threshold
      const mousemoveEvent = new MouseEvent('mousemove', {
        bubbles: true, cancelable: true, clientX: 60, clientY: 60,
      });
      document.dispatchEvent(mousemoveEvent);

      expect(capturedDataTransfer).toBeDefined();
      expect(capturedDataTransfer.getData('text/plain')).toBe('hello');

      // Clean up: trigger mouseup to reset polyfill state
      const mouseupEvent = new MouseEvent('mouseup', {
        bubbles: true, cancelable: true, button: 0,
      });
      document.dispatchEvent(mouseupEvent);
      document.body.removeChild(draggable);
    });

    it('should return empty string for unknown format in getData', () => {
      expect.assertions(1);
      const draggable = document.createElement('div');
      draggable.setAttribute('draggable', 'true');
      document.body.appendChild(draggable);

      let capturedDataTransfer;
      draggable.addEventListener('dragstart', event => {
        capturedDataTransfer = event.dataTransfer;
      });

      const mousedownEvent = new MouseEvent('mousedown', {
        bubbles: true, cancelable: true, clientX: 50, clientY: 50, button: 0,
      });
      draggable.dispatchEvent(mousedownEvent);

      const mousemoveEvent = new MouseEvent('mousemove', {
        bubbles: true, cancelable: true, clientX: 60, clientY: 60,
      });
      document.dispatchEvent(mousemoveEvent);

      expect(capturedDataTransfer.getData('application/json')).toBe('');

      const mouseupEvent = new MouseEvent('mouseup', {
        bubbles: true, cancelable: true, button: 0,
      });
      document.dispatchEvent(mouseupEvent);
      document.body.removeChild(draggable);
    });

    it('should clear specific data format with clearData', () => {
      expect.assertions(2);
      const draggable = document.createElement('div');
      draggable.setAttribute('draggable', 'true');
      document.body.appendChild(draggable);

      let capturedDataTransfer;
      draggable.addEventListener('dragstart', event => {
        capturedDataTransfer = event.dataTransfer;
        capturedDataTransfer.setData('text/plain', 'hello');
        capturedDataTransfer.setData('text/html', '<b>hello</b>');
      });

      const mousedownEvent = new MouseEvent('mousedown', {
        bubbles: true, cancelable: true, clientX: 50, clientY: 50, button: 0,
      });
      draggable.dispatchEvent(mousedownEvent);

      const mousemoveEvent = new MouseEvent('mousemove', {
        bubbles: true, cancelable: true, clientX: 60, clientY: 60,
      });
      document.dispatchEvent(mousemoveEvent);

      capturedDataTransfer.clearData('text/plain');
      expect(capturedDataTransfer.getData('text/plain')).toBe('');
      expect(capturedDataTransfer.getData('text/html')).toBe('<b>hello</b>');

      const mouseupEvent = new MouseEvent('mouseup', {
        bubbles: true, cancelable: true, button: 0,
      });
      document.dispatchEvent(mouseupEvent);
      document.body.removeChild(draggable);
    });
  });

  describe('DragAndDropPolyfill:mousedown', () => {
    it('should not start drag on non-draggable elements', () => {
      expect.assertions(1);
      const nonDraggable = document.createElement('div');
      document.body.appendChild(nonDraggable);

      let dragstartFired = false;
      nonDraggable.addEventListener('dragstart', () => { dragstartFired = true; });

      const mousedownEvent = new MouseEvent('mousedown', {
        bubbles: true, cancelable: true, clientX: 50, clientY: 50, button: 0,
      });
      nonDraggable.dispatchEvent(mousedownEvent);

      const mousemoveEvent = new MouseEvent('mousemove', {
        bubbles: true, cancelable: true, clientX: 60, clientY: 60,
      });
      document.dispatchEvent(mousemoveEvent);

      expect(dragstartFired).toBe(false);

      const mouseupEvent = new MouseEvent('mouseup', {
        bubbles: true, cancelable: true, button: 0,
      });
      document.dispatchEvent(mouseupEvent);
      document.body.removeChild(nonDraggable);
    });

    it('should not start drag on right click', () => {
      expect.assertions(1);
      const draggable = document.createElement('div');
      draggable.setAttribute('draggable', 'true');
      document.body.appendChild(draggable);

      let dragstartFired = false;
      draggable.addEventListener('dragstart', () => { dragstartFired = true; });

      const mousedownEvent = new MouseEvent('mousedown', {
        bubbles: true, cancelable: true, clientX: 50, clientY: 50, button: 2,
      });
      draggable.dispatchEvent(mousedownEvent);

      const mousemoveEvent = new MouseEvent('mousemove', {
        bubbles: true, cancelable: true, clientX: 60, clientY: 60,
      });
      document.dispatchEvent(mousemoveEvent);

      expect(dragstartFired).toBe(false);

      document.body.removeChild(draggable);
    });
  });

  describe('DragAndDropPolyfill:dead zone', () => {
    it('should not trigger dragstart when mouse moves less than 5px', () => {
      expect.assertions(1);
      const draggable = document.createElement('div');
      draggable.setAttribute('draggable', 'true');
      document.body.appendChild(draggable);

      let dragstartFired = false;
      draggable.addEventListener('dragstart', () => { dragstartFired = true; });

      const mousedownEvent = new MouseEvent('mousedown', {
        bubbles: true, cancelable: true, clientX: 50, clientY: 50, button: 0,
      });
      draggable.dispatchEvent(mousedownEvent);

      // Move less than 5px
      const mousemoveEvent = new MouseEvent('mousemove', {
        bubbles: true, cancelable: true, clientX: 52, clientY: 53,
      });
      document.dispatchEvent(mousemoveEvent);

      expect(dragstartFired).toBe(false);

      const mouseupEvent = new MouseEvent('mouseup', {
        bubbles: true, cancelable: true, button: 0,
      });
      document.dispatchEvent(mouseupEvent);
      document.body.removeChild(draggable);
    });
  });

  describe('DragAndDropPolyfill:drag lifecycle', () => {
    it('should fire dragstart when mouse moves beyond threshold on draggable element', () => {
      expect.assertions(1);
      const draggable = document.createElement('div');
      draggable.setAttribute('draggable', 'true');
      document.body.appendChild(draggable);

      let dragstartFired = false;
      draggable.addEventListener('dragstart', () => { dragstartFired = true; });

      const mousedownEvent = new MouseEvent('mousedown', {
        bubbles: true, cancelable: true, clientX: 50, clientY: 50, button: 0,
      });
      draggable.dispatchEvent(mousedownEvent);

      const mousemoveEvent = new MouseEvent('mousemove', {
        bubbles: true, cancelable: true, clientX: 60, clientY: 60,
      });
      document.dispatchEvent(mousemoveEvent);

      expect(dragstartFired).toBe(true);

      const mouseupEvent = new MouseEvent('mouseup', {
        bubbles: true, cancelable: true, button: 0,
      });
      document.dispatchEvent(mouseupEvent);
      document.body.removeChild(draggable);
    });

    it('should fire dragend on mouseup after a drag', () => {
      expect.assertions(1);
      const draggable = document.createElement('div');
      draggable.setAttribute('draggable', 'true');
      document.body.appendChild(draggable);

      let dragendFired = false;
      draggable.addEventListener('dragend', () => { dragendFired = true; });

      const mousedownEvent = new MouseEvent('mousedown', {
        bubbles: true, cancelable: true, clientX: 50, clientY: 50, button: 0,
      });
      draggable.dispatchEvent(mousedownEvent);

      const mousemoveEvent = new MouseEvent('mousemove', {
        bubbles: true, cancelable: true, clientX: 60, clientY: 60,
      });
      document.dispatchEvent(mousemoveEvent);

      const mouseupEvent = new MouseEvent('mouseup', {
        bubbles: true, cancelable: true, button: 0,
      });
      document.dispatchEvent(mouseupEvent);

      expect(dragendFired).toBe(true);
      document.body.removeChild(draggable);
    });

    it('should find draggable ancestor from nested child', () => {
      expect.assertions(1);
      const draggable = document.createElement('div');
      draggable.setAttribute('draggable', 'true');
      const child = document.createElement('span');
      draggable.appendChild(child);
      document.body.appendChild(draggable);

      let dragstartFired = false;
      draggable.addEventListener('dragstart', () => { dragstartFired = true; });

      const mousedownEvent = new MouseEvent('mousedown', {
        bubbles: true, cancelable: true, clientX: 50, clientY: 50, button: 0,
      });
      child.dispatchEvent(mousedownEvent);

      const mousemoveEvent = new MouseEvent('mousemove', {
        bubbles: true, cancelable: true, clientX: 60, clientY: 60,
      });
      document.dispatchEvent(mousemoveEvent);

      expect(dragstartFired).toBe(true);

      const mouseupEvent = new MouseEvent('mouseup', {
        bubbles: true, cancelable: true, button: 0,
      });
      document.dispatchEvent(mouseupEvent);
      document.body.removeChild(draggable);
    });
  });
});
