//
// This is only a SKELETON file for the 'All Your Base' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export const convert = (digits, baseFrom, baseTo) => {
  if (baseFrom < 2 ) {
    throw 'Wrong input base';
  }
  if (baseTo < 2 ) {
    throw 'Wrong output base';
  }
  if (digits.length < 1 || (digits[0] == 0 && digits.length > 1)) {
    throw 'Input has wrong format'
  }
  if (digits[0] == 0 && digits.length == 1){
    return [0];
  }
  let tmp = 0;
  for (let place = 0; place < digits.length; ++place) {
    if (digits[place] < 0  || (digits[place] >= baseFrom)){
      throw 'Input has wrong format';
    }
    tmp += (digits[digits.length - place -1] * (baseFrom ** place));
  }
  let result = [];
  while (tmp > 0){
    result.push(tmp % baseTo);
    tmp = Math.floor(tmp/baseTo);
  }
  return result.reverse()
};
